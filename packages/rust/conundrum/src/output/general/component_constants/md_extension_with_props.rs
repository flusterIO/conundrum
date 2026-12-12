use crate::output::general::component_constants::auto_inserted_component_name::AutoInsertedComponentName;

/// Components that don't use the traditional markdown syntax, but integrate the jsx-like property
/// parser in some way.
pub enum MDExtensionWithProps {
    CodeBlock,
}
