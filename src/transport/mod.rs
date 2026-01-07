use anyhow::Result;

use crate::{cli::RunMode, server::Hotline};

mod http;
mod stdio;

pub async fn run(mode: RunMode, server: Hotline) -> Result<()> {
    match mode {
        RunMode::Stdio => stdio::run(server).await,
        RunMode::Http { port } => http::run(server, port).await,
    }
}
