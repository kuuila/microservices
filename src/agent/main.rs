use tokio::sync::RwLock;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use tracing::info;

/// Agent Service - Orchestrates AI agent behavior with ReAct pattern

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRequest {
    pub agent_id: String,
    pub session_id: String,
    pub task: String,
    pub tools: Vec<String>,
    pub max_iterations: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub agent_id: String,
    pub session_id: String,
    pub result: String,
    pub iterations: u32,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thought {
    pub thought: String,
    pub action: String,
    pub observation: String,
}

pub struct AgentService {
    agents: RwLock<HashMap<String, AgentState>>,
}

#[derive(Debug, Clone)]
pub struct AgentState {
    pub id: String,
    pub session_history: Vec<Thought>,
    pub tools_available: Vec<String>,
}

impl AgentService {
    pub fn new() -> Self {
        info!("Initializing Agent Service");
        Self {
            agents: RwLock::new(HashMap::new()),
        }
    }
    
    pub async fn invoke(&self, request: AgentRequest) -> AgentResponse {
        info!("Agent {} processing task: {}", request.agent_id, request.task);
        
        let max_iterations = request.max_iterations.unwrap_or(10);
        let mut iterations = 0;
        
        // Simulate ReAct loop (Reasoning + Action)
        let mut result = String::new();
        
        // In production: loop with LLM calls
        iterations += 1;
        result = format!(
            "Agent {} completed task in {} iterations.\nTask: {}\nTools used: {:?}",
            request.agent_id,
            iterations,
            request.task,
            request.tools
        );
        
        AgentResponse {
            agent_id: request.agent_id,
            session_id: request.session_id,
            result,
            iterations,
            status: "completed".to_string(),
        }
    }
    
    pub async fn list_agents(&self) -> Vec<AgentInfo> {
        let agents = self.agents.read().await;
        agents.values().map(|a| AgentInfo {
            id: a.id.clone(),
            tools_count: a.tools_available.len(),
        }).collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInfo {
    pub id: String,
    pub tools_count: usize,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("🤖 Agent Service starting on :8082");
    
    let service = AgentService::new();
    
    let addr = "0.0.0.0:8082";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ Agent Service listening on {}", addr);
    
    loop {
        let (mut socket, _) = listener.accept().await.unwrap();
        let service = service.clone();
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let _request = String::from_utf8_lossy(&buf[..n]);
            
            let response = serde_json::json!({
                "service": "agent",
                "status": "ok",
                "message": "Agent service ready"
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
