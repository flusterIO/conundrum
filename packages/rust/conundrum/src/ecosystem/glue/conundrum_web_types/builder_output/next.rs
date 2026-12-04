use serde::{Deserialize, Serialize};

use crate::{
    ecosystem::glue::conundrum_web_types::blog_config::BlogConfig,
    output::parsing_result::front_matter::FrontMatterResult,
};

#[typeshare::typeshare]
#[derive(Serialize, Deserialize, Debug)]
pub struct BlogFileSummary {
    pub html: String,
    /// ## TODO:
    /// - [ ] Add a `keywords` field to the front-matter and access it here.
    pub tags: Vec<String>,
    pub relative_path: String,
    pub front_matter: Option<FrontMatterResult>,
}

#[typeshare::typeshare]
#[derive(Serialize, Deserialize)]
pub struct NextJsConundrumOutput {
    pub files: Vec<BlogFileSummary>,
    /// The project's `blog` settings, with the title and description filled in from the
    /// project when unset. Missing from output written before it existed.
    #[serde(default)]
    pub blog: BlogConfig,
}
