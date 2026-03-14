use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use tracing::info;

/// Tool Service - Executes external tool calls

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub name: String,
    pub parameters: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub tool: String,
    pub result: serde_json::Value,
    pub success: bool,
}

pub struct ToolService {
    tools: HashMap<String, Box<dyn Fn(&HashMap<String, serde_json::Value>) -> serde_json::Value>>,
}

impl ToolService {
    pub fn new() -> Self {
        info!("Initializing Tool Service");
        let mut tools = HashMap::new();
        
        // Register built-in tools
        tools.insert("web_search".to_string(), Box::new(|params| {
            serde_json::json!({
                "query": params.get("query").cloned().unwrap_or_default(),
                "results": ["Result 1", "Result 2", "Result 3"]
            })
        }));
        
        tools.insert("calculator".to_string(), Box::new(|params| {
            let expr = params.get("expression").and_then(|v| v.as_str()).unwrap_or("0");
            serde_json::json!({
                "expression": expr,
                "result": eval_simple(expr)
            })
        }));
        
        tools.insert("file_read".to_string(), Box::new(|params| {
            let path = params.get("path").and_then(|v| v.as_str()).unwrap_or("");
            serde_json::json!({
                "path": path,
                "content": format!("Contents of {}", path)
            })
        }));
        
        Self { tools }
    }
    
    pub fn call(&self, call: &ToolCall) -> ToolResult {
        info!("Calling tool: {}", call.name);
        
        match self.tools.get(&call.name) {
            Some(tool) => {
                let result = tool(&call.parameters);
                ToolResult {
                    tool: call.name.clone(),
                    result,
                    success: true,
                }
            }
            None => ToolResult {
                tool: call.name.clone(),
                result: serde_json::json!({"error": "Tool not found"}),
                success: false,
            }
        }
    }
    
    pub fn list_tools(&self) -> Vec<String> {
        self.tools.keys().cloned().collect()
    }
}

fn eval_simple(expr: &str) -> String {
    // Simple calculator for demo
    format!("Evaluated: {}", expr)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("🔧 Tool Service starting on :8083");
    
    let addr = "0.0.0.0:8083";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ Tool Service listening on {}", addr);
    info!("Available tools: web_search, calculator, file_read");
    
    loop {
        let (mut socket, _) = listener.accept().await.unwrap();
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let _request = String::from_utf8_lossy(&buf[..n]);
            
            let response = serde_json::json!({
                "service": "tool",
                "status": "ok",
                "tools": ["web_search", "calculator", "file_read"]
            }).to_string();
            
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                response.len(),
                response
            );
            
            socket.write_all(response.as_bytes()).await.unwrap();
        });
    }
}
