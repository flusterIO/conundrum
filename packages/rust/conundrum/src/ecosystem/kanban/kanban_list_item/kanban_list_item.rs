use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    lifted_models::primitives::date_time::DateTime,
    output::{html::dom::dom_id::DOMId, parsing_result::tag_result::TagResult},
};

/// A bibliography entry linked to a card.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanBibEntry {
    pub id: String,
    pub citation_key: Option<String>,
    pub title: String,
}

/// A card. Moving one changes only its `list_id`, and a `sort_key` between its new neighbors'.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanListItem {
    pub list_id: DOMId,
    pub title: String,
    pub id: DOMId,
    /// What a note embeds it by. Not unique: two offline devices can pick the same one.
    pub user_defined_id: Option<String>,
    /// Conundrum source.
    pub body: String,
    pub sort_key: f64,
    pub due_date: Option<DateTime>,
    /// Whether `due_date` is a moment. Otherwise it's a day, and its time means nothing.
    pub due_has_time: Option<bool>,
    /// Whether the host may show the due date in the user's calendar. True when it's left out.
    pub show_in_calendar: Option<bool>,
    pub completed_at: Option<DateTime>,
    // AGENT-TO-DO: FIX THE FUCKING SWIFT MODEL YOU DUMB CUNT... I ***TOLD YOU***, THE LIST ITEM
    // GETS AN ARRAY OF TAGS, AN OPTIONAL TOPIC AND AN OPTIONAL SUBJECT. YOU ARE COMPLETELY
    // INCAPABLE OF ANYTHING MORE COMPLICATED THAN A FUCKING TO-DO LIST.
    // NOW WE NEED A FUCKING VERSION 3 SCHEMA AND A CUSTOM MIGRATION BECAUSE YOU ARE NOTHING BUT ENDLESS FUCKUPS.
    pub tags: Vec<TagResult>,
    pub topic: Option<String>,
    pub subject: Option<String>,
    pub bib_entries: Vec<KanbanBibEntry>,
    /// Who made it and who last changed it: the host's user id and name. Empty until it's shared.
    pub created_by_id: Option<String>,
    pub created_by_name: Option<String>,
    pub edited_by_id: Option<String>,
    pub edited_by_name: Option<String>,
    pub ctime: DateTime,
    pub utime: DateTime,
}
