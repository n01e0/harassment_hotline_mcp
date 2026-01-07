use std::net::SocketAddr;

use anyhow::{Context, Result};
use axum::Router;
use rmcp::transport::{
    StreamableHttpServerConfig, StreamableHttpService,
    streamable_http_server::session::local::LocalSessionManager,
};
use tokio_util::sync::CancellationToken;

use crate::server::Hotline;

pub async fn run(server: Hotline, port: u16) -> Result<()> {
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let cancellation = CancellationToken::new();
    let service: StreamableHttpService<Hotline, LocalSessionManager> = StreamableHttpService::new(
        move || Ok(server.clone()),
        Default::default(),
        StreamableHttpServerConfig {
            stateful_mode: true,
            sse_keep_alive: None,
            cancellation_token: cancellation.child_token(),
        },
    );
    let router = Router::new().nest_service("/mcp", service);

    let listener = tokio::net::TcpListener::bind(addr).await.map_err(|error| {
        tracing::error!(%error, "FATAL: failed to bind http server");
        error
    })?;

    tracing::info!(%addr, "http transport started");

    let shutdown_token = cancellation.clone();
    let server_future = axum::serve(listener, router).with_graceful_shutdown(async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {
                shutdown_token.cancel();
            }
            _ = shutdown_token.cancelled() => {}
        }
    });

    if let Err(error) = server_future.await {
        tracing::warn!(%error, "http transport ended with error");
        return Err(error).context("http server failed");
    }

    tracing::info!("http transport stopped");
    Ok(())
}
