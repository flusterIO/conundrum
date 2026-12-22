use serde::{Deserialize, Serialize};
use typeshare::typeshare;

/// How a `<Network />` finds the notes it shows. The host does the finding; see "Network" in
/// `docs/provider_api.md`.
#[typeshare]
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default, strum_macros::Display, strum_macros::EnumString)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum NetworkStrategy {
    /// The notes the origin links to, the notes those link to, and so on.
    #[default]
    Link,
    /// Notes with the origin's topic.
    Topic,
    /// Notes with the origin's subject.
    Subject,
    /// Notes sharing any bibliography entry with the origin.
    BibEntry,
    /// Notes sharing any tag with the origin.
    Tag,
    /// Every note and every link between them. Used on its own, and needs no origin.
    All,
}
