use tokio::sync::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use tracing::info;

/// Logic Service - Game logic processing

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameAction {
    pub player_id: u64,
    pub action_type: u16,
    pub params: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameResult {
    pub success: bool,
    pub data: HashMap<String, String>,
    pub error: Option<String>,
}

pub struct LogicService {
    active_games: RwLock<HashMap<u64, GameState>>,
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub player_id: u64,
    pub state: HashMap<String, String>,
    pub last_update: chrono::DateTime<chrono::Utc>,
}

impl LogicService {
    pub fn new() -> Self {
        info!("🎮 Initializing Logic Service");
        Self {
            active_games: RwLock::new(HashMap::new()),
        }
    }
    
    pub async fn process_action(&self, action: GameAction) -> GameResult {
        info!("Processing action {} for player {}", action.action_type, action.player_id);
        
        // Process different action types
        match action.action_type {
            2001 => self.handle_move(action).await,
            2002 => self.handle_attack(action).await,
            2003 => self.handle_item_use(action).await,
            2004 => self.handle_trade(action).await,
            2005 => self.handle_chat(action).await,
            _ => GameResult {
                success: false,
                data: HashMap::new(),
                error: Some("Unknown action type".to_string()),
            },
        }
    }
    
    async fn handle_move(&self, action: GameAction) -> GameResult {
        let mut games = self.active_games.write().await;
        let game = games.entry(action.player_id).or_insert_with(|| GameState {
            player_id: action.player_id,
            state: HashMap::new(),
            last_update: chrono::Utc::now(),
        });
        
        game.state.insert("x".to_string(), action.params.get("x").cloned().unwrap_or_default());
        game.state.insert("y".to_string(), action.params.get("y").cloned().unwrap_or_default());
        game.last_update = chrono::Utc::now();
        
        GameResult {
            success: true,
            data: game.state.clone(),
            error: None,
        }
    }
    
    async fn handle_attack(&self, action: GameAction) -> GameResult {
        info!("Player {} attacking!", action.player_id);
        
        let damage: u32 = action.params.get("damage")
            .and_then(|v| v.parse().ok())
            .unwrap_or(10);
        
        let mut result = HashMap::new();
        result.insert("damage".to_string(), damage.to_string());
        result.insert("target_hp".to_string(), "100".to_string());
        
        GameResult {
            success: true,
            data: result,
            error: None,
        }
    }
    
    async fn handle_item_use(&self, action: GameAction) -> GameResult {
        let item_id = action.params.get("item_id").cloned().unwrap_or_default();
        
        GameResult {
            success: true,
            data: HashMap::from([
                ("item_used".to_string(), item_id),
                ("result".to_string(), "success".to_string()),
            ]),
            error: None,
        }
    }
    
    async fn handle_trade(&self, action: GameAction) -> GameResult {
        GameResult {
            success: true,
            data: HashMap::from([
                ("trade_id".to_string(), "trade_123".to_string()),
                ("status".to_string(), "pending".to_string()),
            ]),
            error: None,
        }
    }
    
    async fn handle_chat(&self, action: GameAction) -> GameResult {
        let message = action.params.get("message").cloned().unwrap_or_default();
        
        info!("Player {} chat: {}", action.player_id, message);
        
        GameResult {
            success: true,
            data: HashMap::from([
                ("message_id".to_string(), "msg_123".to_string()),
                ("sent".to_string(), "true".to_string()),
            ]),
            error: None,
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("🎮 Logic Service starting on :20001");
    
    let service = Arc::new(LogicService::new());
    let addr = "0.0.0.0:20001";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ Logic Service listening on {}", addr);
    
    loop {
        let (mut socket, _) = listener.accept().await?;
        let service = service.clone();
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let _request = String::from_utf8_lossy(&buf[..n]);
            
            let response = serde_json::json!({
                "service": "logic",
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
