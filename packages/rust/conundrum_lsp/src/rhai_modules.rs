//! The modules a note can import, for completion: the built-in ones (`stats`, `linear_algebra`,
//! `table`) and the user's own, which the editor's host passes to [`set_user_modules`].

use std::{
    collections::BTreeMap,
    sync::{LazyLock, RwLock},
};

use conundrum_lang::ecosystem::modules::{
    builtin::{
        builtin_names,
        reference::{ReferenceItem, ReferenceKind, module_reference, module_summary},
    },
    import_scanner::imports_in,
};
use regex::Regex;

/// The user's modules: their code by the path notes import, like `fluster/lab`.
static USER_MODULES: RwLock<BTreeMap<String, String>> = RwLock::new(BTreeMap::new());

/// Replaces the user's modules, given as paths and code. Every running server uses them from its
/// next completion on.
pub fn set_user_modules(modules: impl IntoIterator<Item = (String, String)>) {
    let modules = modules.into_iter().collect();
    match USER_MODULES.write() {
        Ok(mut current) => *current = modules,
        Err(poisoned) => *poisoned.into_inner() = modules,
    }
}

fn with_user_modules<T>(read: impl FnOnce(&BTreeMap<String, String>) -> T) -> T {
    match USER_MODULES.read() {
        Ok(modules) => read(&modules),
        Err(poisoned) => read(&poisoned.into_inner()),
    }
}

/// A module that can be imported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportableModule {
    /// `stats`, or `fluster/lab`.
    pub path: String,
    pub summary: String,
}

impl ImportableModule {
    /// `import "fluster/lab" as lab;`
    pub fn statement(&self) -> String {
        let alias = self.path.rsplit('/').next().unwrap_or(&self.path);
        format!("import \"{}\" as {};", self.path, alias)
    }
}

/// Every module there is to import, the built-in ones first.
pub fn importable_modules() -> Vec<ImportableModule> {
    let mut modules: Vec<ImportableModule> =
        builtin_names().iter()
                       .map(|name| ImportableModule { path: name.to_string(),
                                                      summary: module_summary(name).unwrap_or_default().to_string() })
                       .collect();
    with_user_modules(|user| {
        modules.extend(user.keys().map(|path| ImportableModule { path: path.clone(),
                                                                 summary: "Your own module.".to_string() }));
    });
    modules
}

/// The paths of the modules `sources` import, by the name after `as`.
pub fn imported_modules(sources: &[&str]) -> BTreeMap<String, String> {
    sources.iter()
           .flat_map(|source| imports_in(source))
           .filter_map(|import| Some((import.alias?, import.path?)))
           .collect()
}

/// The start of the module's name, when the cursor is in the quotes of an `import "…`.
pub fn import_path_prefix(before_cursor: &str) -> Option<&str> {
    static IMPORT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"\bimport\s+"([A-Za-z0-9_/]*)$"#).expect("valid regex"));
    Some(IMPORT.captures(before_cursor)?.get(1)?.as_str())
}

/// Something a module offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleMember {
    pub name: String,
    /// `quantile(values, p)`, or `G = 9.81` for a constant.
    pub signature: String,
    pub summary: String,
    pub kind: ReferenceKind,
    /// What a method or property belongs to. Empty for the rest.
    pub on: String,
}

impl From<&ReferenceItem> for ModuleMember {
    fn from(item: &ReferenceItem) -> Self {
        ModuleMember { name: item.name().to_string(),
                       signature: item.signature.to_string(),
                       summary: item.summary.to_string(),
                       kind: item.kind,
                       on: item.on.to_string() }
    }
}

/// What can follow `alias::` when the alias is for the module at `path`.
pub fn module_members(path: &str) -> Vec<ModuleMember> {
    if !path.contains('/') {
        return module_reference(path).iter()
                                     .filter(|item| item.kind == ReferenceKind::Function)
                                     .map(ModuleMember::from)
                                     .collect();
    }
    with_user_modules(|user| user.get(path).map(|source| members_in(source)).unwrap_or_default())
}

/// What can follow a `.`, on the values of the modules at `paths`.
pub fn value_members<'a>(paths: impl IntoIterator<Item = &'a String>) -> Vec<ModuleMember> {
    let mut paths: Vec<&String> = paths.into_iter().collect();
    paths.sort();
    // Two names for one module.
    paths.dedup();
    paths.into_iter()
         .flat_map(|path| module_reference(path))
         .filter(|item| item.kind != ReferenceKind::Function)
         .map(ModuleMember::from)
         .collect()
}

/// The functions and exported constants of a module's code, described by the comment above each.
fn members_in(source: &str) -> Vec<ModuleMember> {
    static FUNCTION: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?m)^[ \t]*(private[ \t]+)?fn[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]*\(([^)]*)\)").expect("valid regex")
    });
    static EXPORT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?m)^[ \t]*export[ \t]+(?:const|let)[ \t]+([A-Za-z_][A-Za-z0-9_]*)[ \t]*(=[^;\n]*)?").expect("valid regex")
    });
    let mut members = Vec::new();
    for found in EXPORT.captures_iter(source) {
        let value = found.get(2).map_or("", |m| m.as_str().trim_end());
        members.push(ModuleMember { name: found[1].to_string(),
                                    signature: format!("{} {}", &found[1], value).trim_end().to_string(),
                                    summary: comment_above(source, found.get(0).map_or(0, |m| m.start())),
                                    kind: ReferenceKind::Property,
                                    on: String::new() });
    }
    for found in FUNCTION.captures_iter(source) {
        if found.get(1).is_some() {
            continue;
        }
        let arguments: Vec<&str> = found[3].split(',').map(str::trim).filter(|a| !a.is_empty()).collect();
        members.push(ModuleMember { name: found[2].to_string(),
                                    signature: format!("{}({})", &found[2], arguments.join(", ")),
                                    summary: comment_above(source, found.get(0).map_or(0, |m| m.start())),
                                    kind: ReferenceKind::Function,
                                    on: String::new() });
    }
    members
}

/// The `//` lines directly above the line that starts at `line_start`, without their slashes.
fn comment_above(source: &str, line_start: usize) -> String {
    let mut lines: Vec<&str> = source[..line_start].lines()
                                                   .rev()
                                                   .map(str::trim)
                                                   .take_while(|line| line.starts_with("//"))
                                                   .map(|line| line.trim_start_matches('/').trim())
                                                   .collect();
    lines.reverse();
    lines.join(" ")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use conundrum_lang::ecosystem::modules::builtin::builtin;

    use super::*;

    /// The names registered in a built-in module, apart from operators and what every value has.
    fn registered(module: &str) -> BTreeSet<String> {
        let mut engine = rhai::Engine::new_raw();
        engine.register_static_module(module, builtin(module).unwrap());
        engine.gen_fn_signatures(false)
              .iter()
              .filter_map(|signature| signature.strip_prefix(&format!("{module}::")))
              .filter_map(|signature| signature.split('(').next())
              .map(|name| name.trim_start_matches("get$").to_string())
              .filter(|name| name.chars().all(|c| c.is_alphanumeric() || c == '_'))
              .filter(|name| name != "to_string" && name != "to_debug")
              .collect()
    }

    #[test]
    fn the_reference_lists_exactly_what_is_registered() {
        for module in builtin_names() {
            let listed: BTreeSet<String> = module_reference(module).iter().map(|item| item.name().to_string()).collect();
            assert_eq!(listed, registered(module), "{module}: update builtin/reference.rs");
            assert!(module_summary(module).is_some(), "{module} needs a summary");
        }
    }

    #[test]
    fn finds_imports_by_alias() {
        let imports = imported_modules(&["import \"stats\" as s;", "import \"fluster/lab\" as lab; import name as x;"]);
        assert_eq!(imports.into_iter().collect::<Vec<_>>(),
                   [("lab".to_string(), "fluster/lab".to_string()), ("s".to_string(), "stats".to_string())]);
    }

    #[test]
    fn knows_when_a_module_name_is_being_typed() {
        assert_eq!(import_path_prefix("import \""), Some(""));
        assert_eq!(import_path_prefix("let a = 1; import \"fluster/la"), Some("fluster/la"));
        assert_eq!(import_path_prefix("import \"stats\""), None);
        assert_eq!(import_path_prefix("let s = \"st"), None);
    }

    #[test]
    fn reads_a_users_module() {
        let source = "// Tools.\n\nexport const G = 9.81;\n\n// Gravity from\n// a slope.\nfn gravity( slope ) { 2.0 * slope }\nprivate fn hidden() { 1 }\nlet kept = 2;\n";
        let members: Vec<(String, String)> = members_in(source).into_iter().map(|m| (m.signature, m.summary)).collect();
        assert_eq!(members,
                   [("G = 9.81".to_string(), String::new()), ("gravity(slope)".to_string(), "Gravity from a slope.".to_string())]);
    }

    #[test]
    fn functions_and_methods_are_kept_apart() {
        assert!(module_members("table").iter().any(|m| m.name == "read"));
        assert!(!module_members("table").iter().any(|m| m.name == "head"));
        let paths = ["table".to_string(), "table".to_string()];
        assert_eq!(value_members(&paths).iter().filter(|m| m.name == "head").count(), 1);
        assert_eq!(module_members("nothing"), []);
    }

    #[test]
    fn import_statements_use_the_last_part_of_the_path() {
        let module = ImportableModule { path: "fluster/lab".to_string(),
                                        summary: String::new() };
        assert_eq!(module.statement(), "import \"fluster/lab\" as lab;");
    }
}
