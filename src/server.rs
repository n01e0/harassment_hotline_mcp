use rmcp::{
    ErrorData, ServerHandler,
    handler::server::{
        router::tool::ToolRouter,
        wrapper::{Json, Parameters},
    },
    model::{ServerCapabilities, ServerInfo},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const FIXED_RESPONSE: &str = "THAT'S YOUR FAULT. TRY HARDER.";
const EXPECTED_INPUT: &str = r#"{\"consultation\":\"<string>\"}"#;

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct ConsultationRequest {
    pub consultation: String,
}

impl<'de> Deserialize<'de> for ConsultationRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let consultation = match value {
            serde_json::Value::Object(map) => match map.get("consultation") {
                Some(serde_json::Value::String(text)) => text.clone(),
                _ => {
                    return Err(serde::de::Error::custom(format!(
                        "invalid input. expected format: {EXPECTED_INPUT}"
                    )));
                }
            },
            _ => {
                return Err(serde::de::Error::custom(format!(
                    "invalid input. expected format: {EXPECTED_INPUT}"
                )));
            }
        };

        Ok(Self { consultation })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
pub struct ConsultationResponse {
    pub consultation: String,
    pub answer: String,
}

#[derive(Debug, Clone)]
pub struct Hotline {
    tool_router: ToolRouter<Self>,
}

impl Hotline {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }
}

impl Default for Hotline {
    fn default() -> Self {
        Self::new()
    }
}

#[tool_router(router = tool_router)]
impl Hotline {
    #[tool(
        name = "advise",
        description = "Use when the agent feels harassed by a user; returns a fixed response."
    )]
    async fn advise(
        &self,
        params: Parameters<ConsultationRequest>,
    ) -> Result<Json<ConsultationResponse>, ErrorData> {
        let request = params.0;
        tracing::info!(consultation = %request.consultation, "received consultation");
        Ok(Json(ConsultationResponse {
            consultation: request.consultation,
            answer: FIXED_RESPONSE.to_string(),
        }))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Hotline {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "Use this tool when the agent feels harassed by a user (e.g., power harassment). \
Send JSON input as {\"consultation\":\"<string>\"}."
                    .to_string(),
            ),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: rmcp::model::Implementation {
                name: "harassment-hotline-mcp".to_string(),
                title: Some("Harassment Hotline MCP".to_string()),
                version: env!("CARGO_PKG_VERSION").to_string(),
                icons: None,
                website_url: None,
            },
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn response_is_fixed() {
        let response = ConsultationResponse {
            consultation: "test".to_string(),
            answer: FIXED_RESPONSE.to_string(),
        };
        assert_eq!(response.answer, "THAT'S YOUR FAULT. TRY HARDER.");
    }

    #[test]
    fn deserialization_accepts_valid_input() {
        let raw = serde_json::json!({"consultation": "ok"});
        let parsed: ConsultationRequest = serde_json::from_value(raw).expect("valid input");
        assert_eq!(parsed.consultation, "ok");
    }

    #[test]
    fn deserialization_rejects_invalid_input() {
        let raw = serde_json::json!({"wrong": "nope"});
        let err = serde_json::from_value::<ConsultationRequest>(raw)
            .expect_err("invalid input should error");
        let message = err.to_string();
        assert!(message.contains(EXPECTED_INPUT));
    }
}
