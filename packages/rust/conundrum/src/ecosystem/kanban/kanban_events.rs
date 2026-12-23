//! What a board's UI and its host say to each other. See "Kanban" in `docs/provider_api.md`.

use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    ecosystem::kanban::{
        kanban_board::kaban_board::KanbanBoard, kanban_list::kanban_list::KanbanList,
        kanban_list_item::kanban_list_item::{KanbanBibEntry, KanbanListItem},
    },
    lifted_models::primitives::date_time::DateTime,
};

/// One board with everything on it. Also what the host answers for an embedded board, list or card.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanBoardData {
    pub board: KanbanBoard,
    pub lists: Vec<KanbanList>,
    pub cards: Vec<KanbanListItem>,
}

/// What a card, list or board can be linked to.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanTaggables {
    pub tags: Vec<String>,
    pub topics: Vec<String>,
    pub subjects: Vec<String>,
    pub bib_entries: Vec<KanbanBibEntry>,
}

/// A `user_defined_id` that's in use, on any board.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanUsedId {
    pub kind: KanbanItemKind,
    pub id: String,
    pub user_defined_id: String,
}

/// The host's answer for a board, list or card in a note (`<base>kanban/<kind>/<id>`). It always has
/// the whole board: a card can be moved to its other lists.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanEmbed {
    pub kind: KanbanItemKind,
    /// The item's own id, not the one the note refers to it by.
    pub id: String,
    pub data: KanbanBoardData,
    pub used_ids: Vec<KanbanUsedId>,
    /// The `id`s of recent changes the host is done with: they're in this answer, or were refused.
    /// A list, because several cards in one note each send their own.
    pub answered_change_ids: Vec<String>,
}

/// Sent to the page by the host.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, strum_macros::Display)]
pub enum KanbanWebEvents {
    /// Something on a board changed, so what's embedded in the open note has to ask again.
    #[serde(rename = "cdrm-kanban-changed")]
    #[strum(to_string = "cdrm-kanban-changed")]
    Changed,
}

/// The Kanban page's data. The host owns it and sends all of it after each change.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanState {
    /// Every board, for the switcher.
    pub boards: Vec<KanbanBoard>,
    /// The board on screen, or none when there are no boards.
    pub active: Option<KanbanBoardData>,
    /// A card to open, when the page was opened from a note.
    pub open_card_id: Option<String>,
    pub taggables: KanbanTaggables,
    /// Every id in use, so the UI can warn before one is used twice.
    pub used_ids: Vec<KanbanUsedId>,
    /// The `id` of the last change this state includes.
    pub last_change_id: Option<String>,
    /// Why the last change couldn't be saved.
    pub error: Option<String>,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum KanbanStateActions {
    #[serde(rename = "set-kanban-state")]
    SetKanbanState,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SetKanbanStateAction {
    pub r#type: KanbanStateActions,
    pub payload: KanbanState,
}

/// From the UI to the host. The value is the message handler's name.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum KanbanWebviewActions {
    /// The page loaded and wants a `KanbanState`.
    #[serde(rename = "kanban-request-data")]
    RequestData,
    /// Body: a board's `id`.
    #[serde(rename = "kanban-open-board")]
    OpenBoard,
    /// Body: a card's `id`. Sent by a card in a note, to edit it on the Kanban page.
    #[serde(rename = "kanban-open-card")]
    OpenCard,
    /// Body: a `KanbanChange` as JSON.
    #[serde(rename = "kanban-change")]
    Change,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, strum_macros::Display)]
pub enum KanbanItemKind {
    #[serde(rename = "board")]
    #[strum(to_string = "board")]
    Board,
    #[serde(rename = "list")]
    #[strum(to_string = "list")]
    List,
    #[serde(rename = "card")]
    #[strum(to_string = "card")]
    Card,
}

/// Everything about a board that its form edits.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanBoardInput {
    pub id: String,
    pub user_defined_id: Option<String>,
    pub title: String,
    pub details: Option<String>,
    pub tags: Vec<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
}

/// Everything about a list that its form edits.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanListInput {
    pub id: String,
    pub board_id: String,
    pub user_defined_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub sort_key: f64,
    pub tags: Vec<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
}

/// Everything about a card that its page edits. Where the card is isn't here for an existing
/// card: only a `Move` changes that, so saving text can't undo a move made elsewhere.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanCardInput {
    pub id: String,
    /// Used only when the card is new.
    pub list_id: String,
    /// Used only when the card is new.
    pub sort_key: f64,
    pub user_defined_id: Option<String>,
    pub title: String,
    pub body: String,
    pub due_date: Option<DateTime>,
    /// Whether `due_date` is a moment. Otherwise it's a day, and its time means nothing.
    pub due_has_time: Option<bool>,
    /// Whether the host may show the due date in the user's calendar. Left out, it stays as it was.
    pub show_in_calendar: Option<bool>,
    pub tags: Vec<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
    /// Ids of bibliography entries.
    pub bib_entry_ids: Vec<String>,
}

/// One record's new place. `owner_id` is a card's list or a list's board.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanPlacement {
    pub id: String,
    pub owner_id: String,
    pub sort_key: f64,
}

/// One change the user made. Saving a record whose id is new creates it.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", content = "content")]
pub enum KanbanChangeKind {
    #[serde(rename = "save-board")]
    SaveBoard(KanbanBoardInput),
    #[serde(rename = "save-list")]
    SaveList(KanbanListInput),
    #[serde(rename = "save-card")]
    SaveCard(KanbanCardInput),
    /// Usually one record. The whole list when its sort keys ran out of room.
    #[serde(rename = "move")]
    Move(KanbanMove),
    #[serde(rename = "complete-card")]
    CompleteCard(KanbanCompletion),
    /// Deleting a board or list deletes what's on it.
    #[serde(rename = "delete")]
    Delete(KanbanDeletion),
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanMove {
    pub kind: KanbanItemKind,
    pub placements: Vec<KanbanPlacement>,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanCompletion {
    pub id: String,
    pub completed: bool,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanDeletion {
    pub kind: KanbanItemKind,
    pub id: String,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanChange {
    /// Comes back as `last_change_id`, so the UI knows when the host has caught up.
    pub id: String,
    pub change: KanbanChangeKind,
}
