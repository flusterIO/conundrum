
use askama::Template;
use conundrum_lang::lang::runtime::traits::conundrum_template::CDRMTemplateRepresentableWithParam;
use strum::IntoEnumIterator;

#[derive(Template, Default)]
#[template(ext = "md", escape="none", path = "docs/embedded/in_content/conundrum.cdrm")]
pub struct DocumentationGenerator {
    pub ctx: crate::generator_context::GeneratorContext
}
