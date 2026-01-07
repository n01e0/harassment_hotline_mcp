mod cli;
mod logging;
mod server;
mod transport;

use anyhow::Result;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    logging::init_tracing();
    let cli = cli::Cli::parse();
    let mode = cli.into_mode();
    let server = server::Hotline::new();
    transport::run(mode, server).await
}
