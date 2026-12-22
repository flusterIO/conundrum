use crate::{
    ecosystem::docgen::component_configs::{
        component_category::ComponentCategory, component_snippet::ComponentSnippet,
        embeddable_component_config::EmbeddableComponentConfig,
    },
    output::general::component_constants::{
        component_ids::EmbeddableComponentId, component_names::EmbeddableComponentName,
    },
};

fn config(id: EmbeddableComponentId,
          name: EmbeddableComponentName,
          description: &str,
          snippet: ComponentSnippet)
          -> EmbeddableComponentConfig {
    EmbeddableComponentConfig { id,
                                names: vec![name],
                                categories: vec![ComponentCategory::SearchAndLinking],
                                description: description.to_string(),
                                // Written directly in `src/embedded/component_docs/kanban-*.mdx`.
                                docs_path: String::new(),
                                is_inline: false,
                                test_quantity_scalar: 0.2,
                                snippets: vec![snippet] }
}

pub fn board_config() -> EmbeddableComponentConfig {
    config(EmbeddableComponentId::KanbanBoard,
           EmbeddableComponentName::KanbanBoard,
           "A Kanban board, with its lists side by side.",
           ComponentSnippet::component("kanban-board", "<KanbanBoard id=\"#{boardId}\" />").with_detail("A whole Kanban board"))
}

pub fn list_config() -> EmbeddableComponentConfig {
    config(EmbeddableComponentId::KanbanList,
           EmbeddableComponentName::KanbanList,
           "One list from a Kanban board.",
           ComponentSnippet::component("kanban-list", "<KanbanList id=\"#{listId}\" />").with_detail("One list of a board"))
}

pub fn card_config() -> EmbeddableComponentConfig {
    config(EmbeddableComponentId::KanbanCard,
           EmbeddableComponentName::KanbanCard,
           "One card from a Kanban board.",
           ComponentSnippet::component("kanban-card", "<KanbanCard id=\"#{cardId}\" />").with_detail("One card, which can be moved to another list"))
}
