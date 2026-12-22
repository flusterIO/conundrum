use crate::lang::lib::{
    shared::common_unions::number_or_sizable::NumberOrSizable,
    ui::{
        components::layout::grid::grid_columns::GridColumnProps,
        shared_props::{sizable::SizablePropsGroup, sizable_option::SizableOption},
    },
};

use askama::Template;
use tw_merge::*;

/// ## Template (HTML)
/// ```askama
/// <div class="{{tw_merge!("cdrm-grid grid w-full p-4 my-6 grid-cols-1", self.sizable.as_ref().cloned().map(|c| c.as_class(crate::lang::lib::ui::shared_props::sizable::SizablePropsOutputTarget::General)).unwrap_or_default(), self.emphasis_classes.clone(), self.columns.as_ref().cloned().map(|c| c.to_css_classes()).unwrap_or_default()) | safe}}"
/// style="{{self.get_responsive_styles()}}{% if let Some(n) = self.cdrmx_columns() %} --cdrmx-columns: {{n}};{% endif %}"
/// >
/// {{children | safe}}
/// </div>
/// ```
#[derive(Template)]
#[template(ext = "html", in_doc = true)]
pub struct GridHtmlTemplate {
    /// `SizablePropsGroup.as_class`` or an empty string because if statements
    /// in a template are a pain in the axx.
    pub sizable: Option<SizablePropsGroup>,
    /// `Emphasis.to_background_classes` or an empty string.
    pub emphasis_classes: String,
    /// The rendered children
    pub children: String,
    pub responsive: Option<NumberOrSizable>,
    pub fit: bool,
    pub columns: Option<GridColumnProps>,
    /// The `cdrmxColumns` property: the columns on a slide.
    pub cdrmx_columns: Option<i64>,
}

impl GridHtmlTemplate {
    pub fn get_responsive_styles(&self) -> String {
        if let Some(responsive) = &self.responsive {
            let sizing = match self.fit {
                true => "auto-fit",
                false => "auto-fill",
            };
            let n = match responsive {
                NumberOrSizable::Number(n) => n.as_float(),
                NumberOrSizable::Sizable(s) => match s {
                    SizableOption::None => 0.0,
                    SizableOption::Small => 120.0,
                    SizableOption::Smedium => 180.0,
                    SizableOption::Medium => 240.0,
                    SizableOption::Large => 320.0,
                    SizableOption::Xl => 480.0,
                    SizableOption::Xxl => 640.0,
                    SizableOption::Fit => 800.0,
                    SizableOption::Full => 1200.0,
                },
            };
            format!(
                "grid-template-columns: repeat({}, minmax({}px, 1fr));",
                sizing,
                n.floor()
            )
        } else {
            String::from("")
        }
    }

    /// The columns the grid has on a presentation's slide, which `cdrmx_presentation.scss` reads
    /// from `--cdrmx-columns` (nothing else does). A slide is a fixed 720px canvas, narrower
    /// than the breakpoints a note's wide layout starts at, so without `cdrmxColumns` a slide
    /// shows the columns of the widest breakpoint given: the layout the grid has on a large
    /// screen. A `responsive` grid without `cdrmxColumns` fits its columns to the slide by itself.
    pub fn cdrmx_columns(&self) -> Option<i64> {
        if let Some(n) = self.cdrmx_columns {
            return Some(n.clamp(1, 12));
        }
        if self.responsive.is_some() {
            return None;
        }
        self.columns
            .as_ref()
            .and_then(|c| c.widest_columns())
            .map(|n| n.clamp(1, 12))
    }

    // pub fn get_grid_styles(&self) -> String {}
    pub fn get_container_classes(&self) -> String {
        let mut classes: Vec<&str> = Vec::new();
        // if self.fit && self.responsive {

        // }
        String::from_iter(classes)
    }
}
