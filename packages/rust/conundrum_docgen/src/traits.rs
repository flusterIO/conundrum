use core::panic;

use askama::Template;

use crate::{
    errors::{DocGenError, DocGenResult},
    workspace_utils::get_workspace_root_duplicate::{get_fluster_root, get_workspace_root},
};

pub trait DocGenTemplate: Template {
    fn descriptive_label() -> String;
    fn gather_data() -> Self;
    /// Writes the output to a path relative to the Conundrum repository root.
    fn generate(&self, repo_root_relative_path: String) -> DocGenResult<()> {
        self.generate_at(std::path::Path::new(&get_workspace_root()).join(repo_root_relative_path))
    }
    /// Writes the output to a path relative to the Fluster repository root.
    fn generate_in_fluster(&self, fluster_root_relative_path: String) -> DocGenResult<()> {
        self.generate_at(std::path::Path::new(&get_fluster_root()).join(fluster_root_relative_path))
    }
    fn generate_at(&self, output_path: std::path::PathBuf) -> DocGenResult<()> {
        let res = self.render().map_err(|e| {
                                    eprintln!("Error: {:#?}", e);
                                    DocGenError::TemplateRenderError(Self::descriptive_label())
                                })?;
        if let Some(parent) = output_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(output_path.clone(), res).inspect_err(|_| {
                                                    panic!("Failed to write the {} output to the proper path at {:?}",
                                                           Self::descriptive_label(),
                                                           output_path)
                                                });

        Ok(())
    }
}
