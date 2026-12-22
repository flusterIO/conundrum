use serde::{Deserialize, Serialize};
use typeshare::typeshare;

/// The kinds of asset a note can embed from the host's library.
#[typeshare]
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, specta::Type)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Enum))]
pub enum AssetType {
    /// A recording: the `Audio` component and `audio:` links.
    Audio,
    /// A library image: the `Image` component with a library name or path as its `src`.
    Image,
    /// A library video: the `Video` component by id, and `video:` links.
    Video,
    /// A 3D model: the `Model` component.
    Model,
    /// A dataset: `<Table data="…">` and the plots' `data="…"`.
    Dataset,
    /// A PDF, one page of which is shown as an image: the `PDF` component.
    Pdf,
}

/// One asset a note uses, by the id the note refers to it with. Hosts use these to find a note's
/// assets, for example to bundle a note with them when it's shared.
#[typeshare]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash, specta::Type)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct AssetReferenceResult {
    pub asset_type: AssetType,
    /// The asset's id (or, for images, its library name or path) as the note writes it.
    pub id: String,
}
