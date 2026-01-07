use anyhow::Result;
use rmcp::{ServiceExt, transport::stdio};

use crate::server::Hotline;

pub async fn run(server: Hotline) -> Result<()> {
    tracing::info!("starting stdio transport");
    let service = server.serve(stdio()).await?;
    tracing::info!("stdio transport started");

    let cancel_token = service.cancellation_token();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            cancel_token.cancel();
        }
    });

    match service.waiting().await {
        Ok(reason) => {
            tracing::info!(?reason, "stdio transport stopped");
            Ok(())
        }
        Err(error) => {
            tracing::warn!(%error, "stdio transport ended with error");
            Err(error.into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::ServiceExt;
    use rmcp::model::CallToolRequestParam;
    use serde_json::Value;
    use std::time::Duration;
    use tokio::time::timeout;

    #[tokio::test]
    async fn stdio_round_trip() -> anyhow::Result<()> {
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let server_task = tokio::spawn(async move { Hotline::new().serve(server_io).await });
        let client = timeout(Duration::from_secs(5), async {
            ().serve(client_io).await
        })
        .await??;
        let server = timeout(Duration::from_secs(5), server_task).await??;
        let server = server?;

        let tools = client.list_all_tools().await?;
        assert!(tools.iter().any(|tool| tool.name == "advise"));

        let mut args = serde_json::Map::new();
        args.insert(
            "consultation".to_string(),
            Value::String("テスト".to_string()),
        );
        let result = client
            .call_tool(CallToolRequestParam {
                name: "advise".into(),
                arguments: Some(args),
            })
            .await?;

        let structured = result
            .structured_content
            .expect("structured_content should exist");
        let response: crate::server::ConsultationResponse = serde_json::from_value(structured)?;
        assert_eq!(response.consultation, "テスト");
        assert!(!response.answer.is_empty());

        let _ = client.cancel().await;
        let _ = server.cancel().await;
        Ok(())
    }
}
