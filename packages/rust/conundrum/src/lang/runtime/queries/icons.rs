use askama::Template;

use crate::{
    ecosystem::db::parameters::general::pagination::PaginationParams,
    lang::{
        lib::ui::components::{
            attention::icon::supported_icon_names::search_supported_icons, documentation::icon::icon_data::IconData,
        },
        runtime::state::{
            conundrum_error::ConundrumError,
            conundrum_error_variant::{ConundrumErrorVariant, ConundrumResult},
        },
    },
};

/// The HTML of every icon matching the query, for the results container of the `Icon??`
/// documentation.
pub fn search_icons_to_docs_html(query: &str, pagination: PaginationParams) -> ConundrumResult<String> {
    let (limit, offset) = pagination.to_limit_and_offset();
    search_supported_icons(query).into_iter()
                                 .skip(offset)
                                 .take(limit)
                                 .map(|icon| {
                                     IconData::from(icon).render().map_err(|_| {
                ConundrumErrorVariant::InternalParserError(ConundrumError::general_render_error())
            })
                                 })
                                 .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search(query: &str, page: u32) -> String {
        search_icons_to_docs_html(query, PaginationParams { per_page: 1, page }).expect("Renders the icons")
    }

    #[test]
    fn renders_matching_icons() {
        let html = search("rocket", 1);
        assert!(html.contains("copyString('rocket', 'icon-name')"), "{}", html);
        assert!(html.contains(lucide_icons::Icon::Rocket.unicode()), "{}", html);
    }

    #[test]
    fn a_page_past_the_end_is_empty() {
        assert_eq!(search("rocket", 1000), "");
        assert_eq!(search("not an icon", 1), "");
    }
}
