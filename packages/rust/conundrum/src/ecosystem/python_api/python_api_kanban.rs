//! Kanban cards.

use serde::{Deserialize, Serialize};
use typeshare::typeshare;

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonKanbanCard {
    pub id: String,
    pub title: String,
    /// Conundrum source.
    pub text: String,
    /// The titles of its board and list.
    pub board: String,
    pub list: String,
    /// `2026-12-24`, or `2026-12-24 15:30` if it's due at a time. In the Mac's time zone.
    pub due: Option<String>,
    pub done: bool,
    pub tags: Vec<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonKanbanCards {
    pub cards: Vec<PythonKanbanCard>,
}

/// `kanban/query`. A card has to match everything given. The reply is `PythonKanbanCards`, in the
/// order they're shown.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonFindKanbanCards {
    /// Only the card with this id.
    pub id: Option<String>,
    /// A board's or list's id or title.
    pub board: Option<String>,
    pub list: Option<String>,
    /// Text in the card's title or body.
    pub search: Option<String>,
    pub tag: Option<String>,
    pub done: Option<bool>,
}

/// `kanban/update`. The reply is a `PythonKanbanCard`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonUpdateKanbanCard {
    pub id: String,
    pub title: Option<String>,
    pub text: Option<String>,
    /// Written as in `PythonKanbanCard`. Empty text removes it.
    pub due: Option<String>,
    pub done: Option<bool>,
}

/// `kanban/move`, to another list on the same board. The reply is a `PythonKanbanCard`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonMoveKanbanCard {
    pub id: String,
    /// The list's id or title.
    pub list: String,
    /// Counting from 0. At the end if it's left out.
    pub position: Option<u32>,
}
