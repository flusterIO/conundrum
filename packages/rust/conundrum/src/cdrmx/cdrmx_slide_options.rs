use crate::{
    parsers::conundrum::logic::{bool::boolean::ConundrumBoolean, object::object::ConundrumObject},
    utils::serde_utils::SerdeDefaults,
};

#[typeshare::typeshare]
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum ForcedColorScheme {
    Light,
    Dark,
}

#[typeshare::typeshare]
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct CDRMXSlideClasses {
    /// The primary slide container, the section element.
    pub section: String,
    /// The nested container. Used for centering the nested content when requested.
    pub container: String,
}

#[typeshare::typeshare]
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, Default)]
pub struct CDRMXSlideOptions {
    #[serde(default = "SerdeDefaults::default_false_cdrm")]
    pub allow_overflow_x: ConundrumBoolean,
    #[serde(default = "SerdeDefaults::default_false_cdrm")]
    pub allow_overflow_y: ConundrumBoolean,
    #[serde(default = "SerdeDefaults::default_none")]
    pub force_color_scheme: Option<ForcedColorScheme>,
    #[serde(default = "SerdeDefaults::default_true_cdrm")]
    pub center_body: ConundrumBoolean,
    #[serde(default = "SerdeDefaults::default_none")]
    /// If set, the slide will automatically progress to the next index after this duration in
    /// seconds.
    pub duration: Option<i32>,
}

impl From<ConundrumObject> for CDRMXSlideOptions {
    fn from(value: ConundrumObject) -> Self {
        let mut force_color_scheme: Option<ForcedColorScheme> = None;
        if value.get_boolean("dark", None).is_ok_and(|x| x.0) {
            force_color_scheme = Some(ForcedColorScheme::Dark);
        } else if value.get_boolean("light", None).is_ok_and(|x| x.0) {
            force_color_scheme = Some(ForcedColorScheme::Light);
        }

        let duration: Option<i32> = value.get_int("duration", None).ok().map(|x: i64| x as i32);

        CDRMXSlideOptions {
            allow_overflow_x: value.get_boolean("overflowX", None).unwrap_or_default(),
            allow_overflow_y: value.get_boolean("overflowY", None).unwrap_or_default(),
            force_color_scheme,
            center_body: value.get_boolean("centerContent", None).unwrap_or_default(),
            duration,
        }
    }
}

impl CDRMXSlideOptions {
    pub fn to_html_data_attrs(&self) -> CDRMXSlideClasses {
        let mut section_attrs: Vec<String> = Vec::new();
        // let container_attrs: Vec<String> = Vec::new();
        if let Some(d) = self.duration {
            section_attrs.push(format!("data-duration=\"{:?}\"", d));
        }
        CDRMXSlideClasses {
            section: section_attrs.join(" "),
            container: String::new(),
        }
    }

    pub fn to_css_classes(&self) -> CDRMXSlideClasses {
        let mut section_classes: Vec<&str> = vec!["w-full", "h-full"];
        let mut container_classes: Vec<&str> = vec!["w-full", "h-full"];
        if self.allow_overflow_x.0 {
            section_classes.push("overflow-x-auto");
            if !self.allow_overflow_y.0 {
                section_classes.push("overflow-y-hidden");
                section_classes.push("max-h-screen");
            }
        }
        if self.allow_overflow_y.0 {
            section_classes.push("overflow-y-auto");
            if !self.allow_overflow_x.0 {
                section_classes.push("overflow-x-hidden");
                section_classes.push("max-w-screen");
            }
        }
        if let Some(s) = self.force_color_scheme.as_ref() {
            match s {
                ForcedColorScheme::Dark => {
                    section_classes.push("dark");
                }
                ForcedColorScheme::Light => {
                    section_classes.push("light");
                }
            }
        }
        if self.center_body.0 {
            container_classes.push("w-fit");
            container_classes.push("h-fit");
            container_classes.push("max-h-full");
            container_classes.push("max-w-full");
        }
        CDRMXSlideClasses {
            section: tw_merge::merge::tw_merge_slice(&section_classes),
            container: tw_merge::merge::tw_merge_slice(&container_classes),
        }
    }
}
