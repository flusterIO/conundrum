use crate::lang::lib::ui::components::{
    academic::kanban::{
        kanban_board_component::KanbanBoardComponent, kanban_card_component::KanbanCardComponent,
        kanban_list_component::KanbanListComponent,
    },
    component_config::{component_config::ComponentConfig, component_docs::ComponentDocs, component_kind::ComponentKind},
    component_trait::ConundrumComponent,
};

/// The [`ComponentConfig`] of one of the Kanban components: its registry key, kind and documentation.
fn config<T: ConundrumComponent>(full: &str, short: &str) -> ComponentConfig {
    ComponentConfig { name: T::get_component_id().to_component_key(),
                      component_type: ComponentKind::UserEmbeddable,
                      docs: ComponentDocs { full: full.to_string(),
                                            short: short.to_string() } }
}

pub fn kanban_board_component_config() -> ComponentConfig {
    config::<KanbanBoardComponent>(include_str!("../../../../../../embedded/component_docs/kanban-board-full.mdx"),
                                 include_str!("../../../../../../embedded/component_docs/kanban-board-short.mdx"))
}

pub fn kanban_list_component_config() -> ComponentConfig {
    config::<KanbanListComponent>(include_str!("../../../../../../embedded/component_docs/kanban-list-full.mdx"),
                                 include_str!("../../../../../../embedded/component_docs/kanban-list-short.mdx"))
}

pub fn kanban_card_component_config() -> ComponentConfig {
    config::<KanbanCardComponent>(include_str!("../../../../../../embedded/component_docs/kanban-card-full.mdx"),
                                 include_str!("../../../../../../embedded/component_docs/kanban-card-short.mdx"))
}
