//! Flashcards.

use serde::{Deserialize, Serialize};
use typeshare::typeshare;

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonFlashcard {
    pub id: String,
    pub label: String,
    pub question: String,
    pub answer: String,
    /// How to reach the answer.
    pub explanation: Option<String>,
    pub tags: Vec<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
    /// The id of the note it was made from.
    pub note_id: Option<String>,
    pub times_right: u32,
    pub times_wrong: u32,
    #[typeshare(serialized_as = "Option<I54>")]
    pub last_quizzed: Option<i64>,
}

#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonFlashcards {
    pub cards: Vec<PythonFlashcard>,
}

/// `flashcards/create`. The reply is a `PythonFlashcard`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonCreateFlashcard {
    pub label: String,
    pub question: String,
    pub answer: String,
    pub explanation: Option<String>,
    pub tags: Vec<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
    pub note_id: Option<String>,
}

/// How well the user knows a card.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PythonProgress {
    New,
    NeedsWork,
    GoingWell,
}

/// `flashcards/query`. A card has to match everything given. The reply is `PythonFlashcards`, those
/// missed most often first.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonFindFlashcards {
    /// Only the card with this id.
    pub id: Option<String>,
    /// Text anywhere on the card.
    pub search: Option<String>,
    pub tag: Option<String>,
    pub topic: Option<String>,
    pub subject: Option<String>,
    pub progress: Option<PythonProgress>,
}

/// `flashcards/update`. The reply is a `PythonFlashcard`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonUpdateFlashcard {
    pub id: String,
    pub label: Option<String>,
    pub question: Option<String>,
    pub answer: Option<String>,
    /// Empty text removes it.
    pub explanation: Option<String>,
    /// Replaces them all.
    pub tags: Option<Vec<String>>,
    /// Empty text removes it.
    pub topic: Option<String>,
    /// Empty text removes it.
    pub subject: Option<String>,
}

/// `flashcards/delete`. If any id isn't a card, nothing is deleted. The reply is a `PythonDone`.
#[typeshare]
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PythonDeleteFlashcards {
    pub ids: Vec<String>,
}
