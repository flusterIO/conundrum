//! One `<Logic>` block, as the runtime sees it: a cell in the note's notebook.

use std::{
    fmt,
    sync::{Arc, OnceLock, Weak},
};

use rhai::AST;

use crate::{
    ecosystem::modules::import_scanner::{ImportStatement, imports_in},
    parsers::conundrum::rhai::logic_runtime::compile,
};

pub struct LogicCell {
    pub source: String,
    /// Shares nothing with the note, in either direction.
    pub private: bool,
    /// Parsed while the note was rendering (inside `cdrm(…)` output, say), after every other cell
    /// had its place. It reads the note's final variables and passes nothing on.
    pub late: bool,
    /// The modules it imports.
    pub(super) imports: Vec<ImportStatement>,
    compiled: OnceLock<Result<AST, String>>,
}

impl LogicCell {
    /// The compiled code, or what's wrong with it. Compiled once.
    pub fn compiled(&self) -> Result<&AST, &str> {
        self.compiled.get_or_init(|| compile(&self.source)).as_ref().map_err(String::as_str)
    }

    pub fn defines_functions(&self) -> bool {
        self.compiled().is_ok_and(|ast| ast.iter_functions().next().is_some())
    }
}

/// Keeps a block's cell in the note. A `LogicComponent` holds one: when the parser gives up on an
/// attempt (a list item that turns out not to be one) and parses the same text again, the first
/// component is dropped, its handle with it, and the block still counts once.
#[derive(Clone)]
pub struct CellHandle(pub(super) Arc<LogicCell>);

impl CellHandle {
    pub(super) fn new(source: &str, private: bool, late: bool) -> CellHandle {
        CellHandle(Arc::new(LogicCell { source: source.to_string(),
                                        private,
                                        late,
                                        imports: imports_in(source),
                                        compiled: OnceLock::new() }))
    }
}

impl fmt::Debug for CellHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CellHandle")
         .field("private", &self.0.private)
         .field("late", &self.0.late)
         .finish_non_exhaustive()
    }
}

/// A cell's place in the runtime's list.
#[derive(Clone)]
pub(super) enum CellRef {
    /// While the note is being parsed: counts only as long as its component exists.
    Weak(Weak<LogicCell>),
    /// Once parsing is done, or for code that has no component.
    Strong(Arc<LogicCell>),
}

impl CellRef {
    pub fn get(&self) -> Option<Arc<LogicCell>> {
        match self {
            CellRef::Weak(cell) => cell.upgrade(),
            CellRef::Strong(cell) => Some(Arc::clone(cell)),
        }
    }
}
