use tokio::sync::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use tracing::info;
use chrono::{DateTime, Utc};

/// Event Service - Game events and activities management

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameEvent {
    pub event_id: u64,
    pub name: String,
    pub description: String,
    pub event_type: String, // "daily", "weekly", "limited", "permanent"
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
    pub rewards: Vec<Reward>,
    pub conditions: HashMap<String, u32>,
    pub participants: u32,
    pub max_participants: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reward {
    pub item_id: u32,
    pub count: u32,
    pub rarity: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventProgress {
    pub player_id: u64,
    pub event_id: u64,
    pub progress: u32,
    pub claimed: bool,
    pub completed_at: Option<DateTime<Utc>>,
}

pub struct EventService {
    events: RwLock<HashMap<u64, GameEvent>>,
    progress: RwLock<HashMap<(u64, u64), EventProgress>>, // (player_id, event_id) -> progress
}

impl EventService {
    pub fn new() -> Self {
        info!("📅 Initializing Event Service");
        
        let mut events = HashMap::new();
        
        // Daily login event
        let daily_login = GameEvent {
            event_id: 1,
            name: "Daily Login Bonus".to_string(),
            description: "Login daily to receive rewards!".to_string(),
            event_type: "daily".to_string(),
            start_time: Utc::now(),
            end_time: Utc::now() + chrono::Duration::days(30),
            rewards: vec![
                Reward { item_id: 1001, count: 100, rarity: "common".to_string() },
                Reward { item_id: 2001, count: 10, rarity: "rare".to_string() },
            ],
            conditions: HashMap::from([("login_days".to_string(), 1)]),
            participants: 0,
            max_participants: None,
        };
        events.insert(1, daily_login);
        
        // Limited time event
        let limited_event = GameEvent {
            event_id: 2,
            name: "Dragon Slayer Festival".to_string(),
            description: "Defeat the dragon boss to win legendary items!".to_string(),
            event_type: "limited".to_string(),
            start_time: Utc::now(),
            end_time: Utc::now() + chrono::Duration::days(7),
            rewards: vec![
                Reward { item_id: 3001, count: 1, rarity: "legendary".to_string() },
            ],
            conditions: HashMap::from([("boss_kills".to_string(), 10)]),
            participants: 150,
            max_participants: Some(1000),
        };
        events.insert(2, limited_event);
        
        // Weekly dungeon event
        let weekly_dungeon = GameEvent {
            event_id: 3,
            name: "Weekly Dungeon Challenge".to_string(),
            description: "Clear the dungeon 5 times this week!".to_string(),
            event_type: "weekly".to_string(),
            start_time: Utc::now(),
            end_time: Utc::now() + chrono::Duration::weeks(1),
            rewards: vec![
                Reward { item_id: 4001, count: 50, rarity: "epic".to_string() },
            ],
            conditions: HashMap::from([("dungeon_clears".to_string(), 5)]),
            participants: 50,
            max_participants: None,
        };
        events.insert(3, weekly_dungeon);
        
        Self {
            events: RwLock::new(events),
            progress: RwLock::new(HashMap::new()),
        }
    }
    
    pub async fn get_active_events(&self) -> Vec<GameEvent> {
        let events = self.events.read().await;
        let now = Utc::now();
        
        events.values()
            .filter(|e| e.start_time <= now && e.end_time >= now)
            .cloned()
            .collect()
    }
    
    pub async fn get_event(&self, event_id: u64) -> Option<GameEvent> {
        let events = self.events.read().await;
        events.get(&event_id).cloned()
    }
    
    pub async fn update_progress(&self, player_id: u64, event_id: u64, progress: u32) -> EventProgress {
        let mut progress_map = self.progress.write().await;
        
        let ep = EventProgress {
            player_id,
            event_id,
            progress,
            claimed: false,
            completed_at: None,
        };
        
        progress_map.insert((player_id, event_id), ep.clone());
        ep
    }
    
    pub async fn claim_reward(&self, player_id: u64, event_id: u64) -> Option<Vec<Reward>> {
        let events = self.events.read().await;
        let mut progress_map = self.progress.write().await;
        
        let event = events.get(&event_id)?;
        let key = (player_id, event_id);
        
        if let Some(ep) = progress_map.get_mut(&key) {
            if !ep.claimed {
                ep.claimed = true;
                ep.completed_at = Some(Utc::now());
                return Some(event.rewards.clone());
            }
        }
        
        None
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("📅 Event Service starting on :20005");
    
    let service = Arc::new(EventService::new());
    let addr = "0.0.0.0:20005";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ Event Service listening on {}", addr);
    
    loop {
        let (mut socket, _) = listener.accept().await?;
        let service = service.clone();
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let _request = String::from_utf8_lossy(&buf[..n]);
            
            let events = service.get_active_events().await;
            let response = serde_json::json!({
                "service": "event",
                "status": "ok",
                "active_events": events.len()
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
