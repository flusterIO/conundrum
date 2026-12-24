use crate::{
    ecosystem::docgen::component_configs::{
        component_category::ComponentCategory, component_snippet::ComponentSnippet,
        embeddable_component_config::EmbeddableComponentConfig,
    },
    output::general::component_constants::{
        component_ids::EmbeddableComponentId, component_names::EmbeddableComponentName,
    },
};

pub fn config() -> EmbeddableComponentConfig {
    EmbeddableComponentConfig { id: EmbeddableComponentId::Image,
                                names: vec![EmbeddableComponentName::Image],
                                categories: vec![ComponentCategory::Media],
                                description: "Insert an image and size it accordingly.".to_string(),
                                docs_path: "packages/webview_utils/src/features/mdx/embeddable_mdx_components/image/image_component_docs.mdx".to_string(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: snippets() }
}

fn snippets() -> Vec<ComponentSnippet> {
    vec![ComponentSnippet::component("image", "<Image src=\"#{path}\" caption=\"#{Caption}\" />")
             .with_detail("An image from your library"),
         ComponentSnippet::component("image-carousel",
                                     "<Image src={[\"#{first}\", \"#{second}\"]} caption={[\"#{First caption}\", \"#{Second caption}\"]} />")
             .with_detail("Several images in a carousel")]
}
