use std::fs;

use conundrum_lang::lang::runtime::{
    run_conundrum::{ParseConundrumOptions, run_conundrum},
    state::{parse_state::ConundrumCompileTarget, ui_params::UIParams},
};

use crate::errors::{ConundrumCliError, ConundrumCliResult};

pub async fn parse_conundrum(file_path: &str, output: &str) -> ConundrumCliResult<()> {
    log::info!("Parsing conundrum file at {file_path}");
    let content = fs::read_to_string(file_path)
        .map_err(|e| ConundrumCliError::FsError(format!("{:?}", e)))?;
    crate::note_datasets::register_datasets_near(std::path::Path::new(file_path));
    crate::module_providers::use_modules_near(std::path::Path::new(file_path));
    let p = run_conundrum(ParseConundrumOptions {
        content,
        note_id: None,
        modifiers: Vec::new(),
        ui_params: UIParams::default(),
        target: ConundrumCompileTarget::Html,
        hide_components: Vec::new(),
        trusted: true,
    }.for_path(std::path::Path::new(file_path)))
    .map_err(|e| ConundrumCliError::SerializationError)?;
    fs::write(output, p.content).map_err(|e| ConundrumCliError::FsError(format!("{:?}", e)))?;
    Ok(())
}
