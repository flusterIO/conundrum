use serde::{Deserialize, Serialize};
use typeshare::typeshare;

use crate::{
    lifted_models::primitives::date_time::DateTime,
    output::{html::dom::dom_id::DOMId, parsing_result::tag_result::TagResult},
};

/// A board. Its lists name it by id.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct KanbanBoard {
    pub id: DOMId,
    /// What a note embeds it by. Not unique: two offline devices can pick the same one.
    pub user_defined_id: Option<String>,
    pub title: String,
    pub details: Option<String>,
    /// Who made it and who last changed it: the host's user id and name. Empty until it's shared.
    pub created_by_id: Option<String>,
    pub created_by_name: Option<String>,
    pub edited_by_id: Option<String>,
    pub edited_by_name: Option<String>,
    pub ctime: DateTime,
    pub utime: DateTime,
    pub tags: Vec<TagResult>,
    pub topic: Option<String>,
    pub subject: Option<String>,
}
