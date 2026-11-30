use anyhow::Result;

/// Start the Conundrum server and keep its logs visible in the CLI terminal.
pub async fn run_server() -> Result<()> {
    cdrm_server_lib::run_server::run_server(None::<&std::path::Path>).await?;
    Ok(())
}
