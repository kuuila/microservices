use tokio::sync::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use tracing::info;

/// Data Service - Player data management

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerData {
    pub player_id: u64,
    pub name: String,
    pub level: u32,
    pub exp: u64,
    pub gold: u64,
    pub diamond: u32,
    pub hp: u32,
    pub mp: u32,
    pub attributes: Attributes,
    pub inventory: Vec<Item>,
    pub skills: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attributes {
    pub strength: u32,
    pub agility: u32,
    pub intelligence: u32,
    pub vitality: u32,
    pub luck: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub item_id: u32,
    pub count: u32,
    pub bind: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataRequest {
    pub player_id: u64,
    pub operation: String, // "get", "update", "delete"
    pub data: Option<PlayerData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataResponse {
    pub success: bool,
    pub data: Option<PlayerData>,
    pub error: Option<String>,
}

pub struct DataService {
    cache: RwLock<HashMap<u64, PlayerData>>,
}

impl DataService {
    pub fn new() -> Self {
        info!("💾 Initializing Data Service");
        
        // Initialize with some test data
        let mut cache = HashMap::new();
        
        let player1 = PlayerData {
            player_id: 10001,
            name: "Player1".to_string(),
            level: 10,
            exp: 10000,
            gold: 5000,
            diamond: 100,
            hp: 1000,
            mp: 500,
            attributes: Attributes {
                strength: 50,
                agility: 40,
                intelligence: 30,
                vitality: 45,
                luck: 20,
            },
            inventory: vec![
                Item { id: 1, item_id: 1001, count: 10, bind: false },
                Item { id: 2, item_id: 2001, count: 1, bind: true },
            ],
            skills: vec![1, 2, 3],
        };
        
        cache.insert(10001, player1);
        
        Self { cache: RwLock::new(cache) }
    }
    
    pub async fn get_player_data(&self, player_id: u64) -> Option<PlayerData> {
        let cache = self.cache.read().await;
        cache.get(&player_id).cloned()
    }
    
    pub async fn update_player_data(&self, data: PlayerData) -> DataResponse {
        info!("Updating data for player {}", data.player_id);
        
        let mut cache = self.cache.write().await;
        cache.insert(data.player_id, data.clone());
        
        DataResponse {
            success: true,
            data: Some(data),
            error: None,
        }
    }
    
    pub async fn delete_player_data(&self, player_id: u64) -> DataResponse {
        info!("Deleting data for player {}", player_id);
        
        let mut cache = self.cache.write().await;
        cache.remove(&player_id);
        
        DataResponse {
            success: true,
            data: None,
            error: None,
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("💾 Data Service starting on :20002");
    
    let service = Arc::new(DataService::new());
    let addr = "0.0.0.0:20002";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ Data Service listening on {}", addr);
    
    loop {
        let (mut socket, _) = listener.accept().await?;
        let service = service.clone();
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let _request = String::from_utf8_lossy(&buf[..n]);
            
            let response = serde_json::json!({
                "service": "data",
                "status": "ok",
                "cached_players": service.cache.read().await.len()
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
