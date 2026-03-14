use tokio::sync::RwLock;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use tracing::info;

/// LLM Service - Handles large language model interactions

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub model: String,
    pub choices: Vec<Choice>,
    pub usage: Usage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Choice {
    pub message: ChatMessage,
    pub index: u32,
    pub finish_reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

pub struct LlmService {
    request_count: RwLock<u64>,
    sessions: RwLock<HashMap<String, Vec<ChatMessage>>>,
}

impl LlmService {
    pub fn new() -> Self {
        info!("Initializing LLM Service");
        Self {
            request_count: RwLock::new(0),
            sessions: RwLock::new(HashMap::new()),
        }
    }
    
    pub async fn chat(&self, request: ChatRequest) -> ChatResponse {
        let mut count = self.request_count.write().await;
        *count += 1;
        let id = format!("chatcmpl-{}", *count);
        
        info!("LLM Service processing request #{}", count);
        
        // Simulate LLM response (in production, call actual LLM API)
        let response_message = ChatMessage {
            role: "assistant".to_string(),
            content: format!("Echo: {}", request.messages.last().map(|m| m.content.clone()).unwrap_or_default()),
        };
        
        // Store session
        let session_id = id.clone();
        let mut sessions = self.sessions.write().await;
        sessions.insert(session_id.clone(), request.messages);
        
        ChatResponse {
            id,
            model: request.model,
            choices: vec![Choice {
                message: response_message,
                index: 0,
                finish_reason: "stop".to_string(),
            }],
            usage: Usage {
                prompt_tokens: 100,
                completion_tokens: 50,
                total_tokens: 150,
            },
        }
    }
    
    pub async fn stats(&self) -> LlmStats {
        let count = *self.request_count.read().await;
        LlmStats {
            total_requests: count,
            status: "running".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmStats {
    pub total_requests: u64,
    pub status: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("🧠 LLM Service starting on :8081");
    
    let service = LlmService::new();
    
    // Simple HTTP server
    let addr = "0.0.0.0:8081";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ LLM Service listening on {}", addr);
    
    loop {
        let (mut socket, _) = listener.accept().await.unwrap();
        let service = service.clone();
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let request = String::from_utf8_lossy(&buf[..n]);
            
            // Parse and process
            let response = if request.contains("/health") {
                serde_json::json!({"status": "ok"}).to_string()
            } else {
                let req: ChatRequest = serde_json::from_str(r#"{
                    "model": "gpt-4",
                    "messages": [{"role": "user", "content": "Hello"}]
                }"#).unwrap_or(ChatRequest {
                    model: "gpt-4".to_string(),
                    messages: vec![ChatMessage { role: "user".to_string(), content: "Hello".to_string() }],
                    temperature: Some(0.7),
                    max_tokens: Some(1000),
                });
                let resp = service.chat(req).await;
                serde_json::to_string(&resp).unwrap_or_default()
            };
            
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
                response.len(),
                response
            );
            
            socket.write_all(response.as_bytes()).await.unwrap();
        });
    }
}
