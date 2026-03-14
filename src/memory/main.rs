use tokio::sync::RwLock;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use tracing::info;

/// Memory Service - Manages agent memory and context

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub session_id: String,
    pub key: String,
    pub value: String,
    pub timestamp: u64,
    pub embedding: Option<Vec<f32>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryQuery {
    pub session_id: String,
    pub query: String,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryResult {
    pub entries: Vec<MemoryEntry>,
    pub total: usize,
}

pub struct MemoryService {
    short_term: RwLock<HashMap<String, Vec<MemoryEntry>>>,
    long_term: RwLock<HashMap<String, MemoryEntry>>,
}

impl MemoryService {
    pub fn new() -> Self {
        info!("Initializing Memory Service");
        Self {
            short_term: RwLock::new(HashMap::new()),
            long_term: RwLock::new(HashMap::new()),
        }
    }
    
    pub async fn store(&self, entry: MemoryEntry) -> bool {
        info!("Storing memory for session: {}", entry.session_id);
        
        // Short-term memory (session context)
        let mut short = self.short_term.write().await;
        short.entry(entry.session_id.clone())
            .or_insert_with(Vec::new)
            .push(entry.clone());
        
        // Long-term memory (persistent)
        let mut long = self.long_term.write().await;
        let key = format!("{}:{}", entry.session_id, entry.key);
        long.insert(key, entry);
        
        true
    }
    
    pub async fn query(&self, query: MemoryQuery) -> MemoryResult {
        info!("Querying memory for session: {}", query.session_id);
        
        let short = self.short_term.read().await;
        let limit = query.limit.unwrap_or(10);
        
        let entries: Vec<MemoryEntry> = short
            .get(&query.session_id)
            .map(|v| v.iter().take(limit).cloned().collect())
            .unwrap_or_default();
        
        let total = entries.len();
        
        MemoryResult { entries, total }
    }
    
    pub async fn clear_session(&self, session_id: &str) {
        let mut short = self.short_term.write().await;
        short.remove(session_id);
        info!("Cleared memory for session: {}", session_id);
    }
    
    pub async fn stats(&self) -> MemoryStats {
        let short = self.short_term.read().await;
        let long = self.long_term.read().await;
        
        MemoryStats {
            sessions: short.len(),
            total_entries: long.len(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryStats {
    pub sessions: usize,
    pub total_entries: usize,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("🧠 Memory Service starting on :8084");
    
    let service = MemoryService::new();
    
    let addr = "0.0.0.0:8084";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ Memory Service listening on {}", addr);
    
    loop {
        let (mut socket, _) = listener.accept().await.unwrap();
        let service = service.clone();
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let _request = String::from_utf8_lossy(&buf[..n]);
            
            let stats = service.stats().await;
            let response = serde_json::json!({
                "service": "memory",
                "status": "ok",
                "stats": stats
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
