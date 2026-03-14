use tokio::sync::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use tracing::info;

/// DB Service - Database proxy service

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbQuery {
    pub table: String,
    pub operation: String, // "select", "insert", "update", "delete"
    pub conditions: HashMap<String, String>,
    pub data: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DbResponse {
    pub success: bool,
    pub rows: Vec<HashMap<String, String>>,
    pub affected_rows: u32,
    pub error: Option<String>,
}

pub struct DbService {
    // Simplified in-memory database
    tables: RwLock<HashMap<String, Vec<HashMap<String, String>>>>,
}

impl DbService {
    pub fn new() -> Self {
        info!("🗄️ Initializing DB Service");
        
        let mut tables = HashMap::new();
        
        // Players table
        let mut players = Vec::new();
        let mut player = HashMap::new();
        player.insert("id".to_string(), "10001".to_string());
        player.insert("name".to_string(), "Player1".to_string());
        player.insert("level".to_string(), "10".to_string());
        players.push(player);
        tables.insert("players".to_string(), players);
        
        // Items table
        let mut items = Vec::new();
        let mut item = HashMap::new();
        item.insert("id".to_string(), "1".to_string());
        item.insert("item_id".to_string(), "1001".to_string());
        item.insert("name".to_string(), "Iron Sword".to_string());
        items.push(item);
        tables.insert("items".to_string(), items);
        
        Self { tables: RwLock::new(tables) }
    }
    
    pub async fn execute(&self, query: DbQuery) -> DbResponse {
        info!("DB query: {} on {}", query.operation, query.table);
        
        let mut tables = self.tables.write().await;
        
        match query.operation.as_str() {
            "select" => {
                let rows = tables.get(&query.table)
                    .cloned()
                    .unwrap_or_default();
                
                DbResponse {
                    success: true,
                    rows,
                    affected_rows: 0,
                    error: None,
                }
            }
            "insert" => {
                if let Some(data) = query.data {
                    let table = tables.entry(query.table.clone())
                        .or_insert_with(Vec::new);
                    table.push(data.clone());
                    
                    DbResponse {
                        success: true,
                        rows: vec![data],
                        affected_rows: 1,
                        error: None,
                    }
                } else {
                    DbResponse {
                        success: false,
                        rows: vec![],
                        affected_rows: 0,
                        error: Some("No data provided".to_string()),
                    }
                }
            }
            _ => DbResponse {
                success: false,
                rows: vec![],
                affected_rows: 0,
                error: Some("Unsupported operation".to_string()),
            },
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("🗄️ DB Service starting on :20003");
    
    let service = Arc::new(DbService::new());
    let addr = "0.0.0.0:20003";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ DB Service listening on {}", addr);
    
    loop {
        let (mut socket, _) = listener.accept().await?;
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let _request = String::from_utf8_lossy(&buf[..n]);
            
            let response = serde_json::json!({
                "service": "db",
                "status": "ok"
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
