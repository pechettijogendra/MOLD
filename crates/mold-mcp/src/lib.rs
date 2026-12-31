//! mold-mcp — Model Context Protocol server for Mold (M2).
//!
//! Minimal MCP server exposing mold-core's tissue graph inspection.

use mold_core::{Address, Edit, Recipe, Value};
use mold_host::{HostError, Introspector};
use rmcp::model::*;
use rmcp::{ServerHandler, RoleServer};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum McpError {
    #[error("host error: {0}")]
    Host(#[from] HostError),
    #[error("serialization: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid address: {0}")]
    InvalidAddress(String),
}

impl From<McpError> for ErrorData {
    fn from(err: McpError) -> Self {
        ErrorData {
            code: ErrorCode::INTERNAL_ERROR,
            message: err.to_string().into(),
            data: None,
        }
    }
}

/// State shared across MCP handler calls.
pub struct MoldService {
    host: Mutex<Box<dyn Introspector + Send>>,
    recipes: Mutex<HashMap<String, Recipe>>,
}

impl MoldService {
    pub fn new(host: Box<dyn Introspector + Send>) -> Self {
        Self {
            host: Mutex::new(host),
            recipes: Mutex::new(HashMap::new()),
        }
    }
}

impl ServerHandler for MoldService {
    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParam>,
        _context: rmcp::service::RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult {
            tools: vec![
                Tool {
                    name: "mold_list_apps".into(),
                    description: Some("List discoverable running applications".into()),
                    input_schema: Arc::new(serde_json::Map::new()),
                    title: Some("List Apps".into()),
                    output_schema: None,
                    icons: None,
                    annotations: None,
                },
                Tool {
                    name: "mold_inspect".into(),
                    description: Some("Read the full tissue graph of a running app".into()),
                    input_schema: Arc::new(serde_json::Map::from_iter([
                        ("app_id".to_string(), json!({"type": "string"})),
                    ])),
                    title: Some("Inspect".into()),
                    output_schema: None,
                    icons: None,
                    annotations: None,
                },
                Tool {
                    name: "mold_read".into(),
                    description: Some("Read one property of an element".into()),
                    input_schema: Arc::new(serde_json::Map::from_iter([
                        ("address".to_string(), json!({"type": "string"})),
                        ("key".to_string(), json!({"type": "string"})),
                    ])),
                    title: Some("Read".into()),
                    output_schema: None,
                    icons: None,
                    annotations: None,
                },
                Tool {
                    name: "mold_set".into(),
                    description: Some("Set one property on an element".into()),
                    input_schema: Arc::new(serde_json::Map::from_iter([
                        ("address".to_string(), json!({"type": "string"})),
                        ("key".to_string(), json!({"type": "string"})),
                        ("value".to_string(), json!({"type": "string"})),
                    ])),
                    title: Some("Set".into()),
                    output_schema: None,
                    icons: None,
                    annotations: None,
                },
                Tool {
                    name: "mold_apply".into(),
                    description: Some("Apply a recipe to the target app".into()),
                    input_schema: Arc::new(serde_json::Map::from_iter([
                        ("recipe".to_string(), json!({"type": "object"})),
                    ])),
                    title: Some("Apply".into()),
                    output_schema: None,
                    icons: None,
                    annotations: None,
                },
            ],
            next_cursor: None,
        })
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParam,
        _context: rmcp::service::RequestContext<RoleServer>,
    ) -> Result<CallToolResult, ErrorData> {
        let name = request.name.to_string();
        let arguments = request.arguments.unwrap_or_default();

        match name.as_str() {
            "mold_list_apps" => {
                let host = self.host.lock().await;
                let apps = host.enumerate_apps().map_err(McpError::Host)?;
                Ok(CallToolResult::success(vec![Content::text(
                    serde_json::to_string(&apps).map_err(McpError::Serialization)?,
                )]))
            }
            "mold_inspect" => {
                let app_id = arguments
                    .get("app_id")
                    .and_then(|v| v.as_str())
                    .ok_or(McpError::InvalidAddress("missing app_id".into()))?;
                let mut host = self.host.lock().await;
                let tissue = host.read_tissue(app_id).map_err(McpError::Host)?;
                Ok(CallToolResult::success(vec![Content::text(
                    serde_json::to_string(&tissue).map_err(McpError::Serialization)?,
                )]))
            }
            "mold_read" => {
                let address = arguments
                    .get("address")
                    .and_then(|v| v.as_str())
                    .ok_or(McpError::InvalidAddress("missing address".into()))?;
                let key = arguments
                    .get("key")
                    .and_then(|v| v.as_str())
                    .ok_or(McpError::InvalidAddress("missing key".into()))?;
                let addr: Address = serde_json::from_value(json!(address))
                    .map_err(|_| McpError::InvalidAddress(address.into()))?;
                let mut host = self.host.lock().await;
                let el = host.read_element(&addr).map_err(McpError::Host)?;
                match el.properties.get(key) {
                    Some(v) => Ok(CallToolResult::success(vec![Content::text(
                        serde_json::to_string(v).map_err(McpError::Serialization)?,
                    )])),
                    None => Err(McpError::NotFound(format!("key {key} not found")).into()),
                }
            }
            "mold_set" => {
                let address = arguments
                    .get("address")
                    .and_then(|v| v.as_str())
                    .ok_or(McpError::InvalidAddress("missing address".into()))?;
                let key = arguments
                    .get("key")
                    .and_then(|v| v.as_str())
                    .ok_or(McpError::InvalidAddress("missing key".into()))?;
                let value_str = arguments
                    .get("value")
                    .and_then(|v| v.as_str())
                    .ok_or(McpError::InvalidAddress("missing value".into()))?;
                let addr: Address = serde_json::from_value(json!(address))
                    .map_err(|_| McpError::InvalidAddress(address.into()))?;
                let value = parse_value(value_str);
                let mut host = self.host.lock().await;
                host.apply_edit(&Edit::Set {
                    addr,
                    key: key.to_string(),
                    value,
                })
                .map_err(McpError::Host)?;
                Ok(CallToolResult::success(vec![Content::text(
                    "ok",
                )]))
            }
            "mold_apply" => {
                let recipe: Recipe =
                    serde_json::from_value(serde_json::Value::Object(arguments))
                        .map_err(|_| McpError::InvalidAddress("invalid recipe JSON".into()))?;
                let mut host = self.host.lock().await;
                let mut tissue = host.read_tissue(&recipe.target_app).map_err(McpError::Host)?;
                let results = recipe.apply(&mut tissue);
                let id = format!("recipe-{}", recipe.id);
                self.recipes.lock().await.insert(id.clone(), recipe);
                Ok(CallToolResult::success(vec![Content::text(
                    serde_json::to_string(&results).map_err(McpError::Serialization)?,
                )]))
            }
            _ => Err(McpError::NotFound(format!("unknown tool {name}")).into()),
        }
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParam>,
        _context: rmcp::service::RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        Ok(ListResourcesResult {
            resources: vec![],
            next_cursor: None,
        })
    }

    async fn read_resource(
        &self,
        _request: ReadResourceRequestParam,
        _context: rmcp::service::RequestContext<RoleServer>,
    ) -> Result<ReadResourceResult, ErrorData> {
        Err(McpError::NotFound("resource not implemented".into()).into())
    }
}

fn parse_value(s: &str) -> Value {
    if let Some(rest) = s.strip_prefix('#') {
        let b = u32::from_str_radix(rest, 16).unwrap_or(0);
        Value::Color([((b >> 16) & 0xff) as u8, ((b >> 8) & 0xff) as u8, (b & 0xff) as u8, 255])
    } else if let Ok(n) = s.parse::<f64>() {
        Value::Num(n)
    } else if s == "true" || s == "false" {
        Value::Bool(s == "true")
    } else {
        Value::Str(s.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_value_hex() {
        match parse_value("#ff0000") {
            Value::Color([255, 0, 0, 255]) => {}
            _ => panic!("expected red"),
        }
    }

    #[test]
    fn parse_value_num() {
        match parse_value("3.14") {
            Value::Num(3.14) => {}
            _ => panic!("expected 3.14"),
        }
    }
}
