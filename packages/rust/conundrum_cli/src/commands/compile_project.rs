use conundrum_config::ecosystem::project::project_config::ProjectConfig;

use crate::{environments::web::next::write_next_output, errors::ConundrumCliResult};

pub async fn compile_directory(config: &ProjectConfig) -> ConundrumCliResult<()> {
    crate::note_datasets::register_datasets_in(&config.source.input.resolve(), true);
    crate::module_providers::use_modules_in(&config.source.input.resolve());
    let files = config.get_blog_summaries()?;
    write_next_output(files, config)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn compiles_directory() {
        let project = tempfile::tempdir().expect("Makes a folder");
        let (notes, output) = (project.path().join("cdrm"), project.path().join("notes.json"));
        std::fs::create_dir(&notes).expect("Makes the notes folder");
        std::fs::write(notes.join("drag.cdrm"), "---\ntitle: Drag on a cork\n---\n\n# Drag\n").expect("Writes a note");
        // Not `ProjectConfig::read`, which moves the whole process, and every other test, to its folder.
        let config = serde_json::json!({
            "name": "Test",
            "build_target": "next",
            "source": { "input": notes, "output": { "path": output, "format": "html" } },
            "blog": { "storage": "json" },
        });
        let config: ProjectConfig = serde_json::from_value(config).expect("Reads the config");
        compile_directory(&config).await.expect("Parses directory without throwing an error.");
        assert!(std::fs::read_to_string(&output).expect("Writes the notes").contains("Drag on a cork"));
    }
}
