use tokio::sync::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use tracing::info;

/// Center Service - Player center/account management

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerProfile {
    pub player_id: u64,
    pub username: String,
    pub nickname: String,
    pub avatar: String,
    pub vip_level: u32,
    pub created_at: String,
    pub last_login: String,
    pub total_online: u64,
    pub friends: Vec<u64>,
    pub guild_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FriendRequest {
    pub from_player: u64,
    pub to_player: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Guild {
    pub guild_id: u64,
    pub name: String,
    pub leader_id: u64,
    pub members: Vec<u64>,
    pub level: u32,
    pub notice: String,
}

pub struct CenterService {
    profiles: RwLock<HashMap<u64, PlayerProfile>>,
    guilds: RwLock<HashMap<u64, Guild>>,
    friend_requests: RwLock<Vec<FriendRequest>>,
}

impl CenterService {
    pub fn new() -> Self {
        info!("🏠 Initializing Center Service");
        
        let mut profiles = HashMap::new();
        
        // Sample profile
        let profile = PlayerProfile {
            player_id: 10001,
            username: "player1".to_string(),
            nickname: "Hero".to_string(),
            avatar: "avatar_001.png".to_string(),
            vip_level: 1,
            created_at: "2024-01-01 00:00:00".to_string(),
            last_login: "2024-03-14 10:00:00".to_string(),
            total_online: 3600,
            friends: vec![10002, 10003],
            guild_id: Some(1),
        };
        
        profiles.insert(10001, profile);
        
        let mut guilds = HashMap::new();
        let guild = Guild {
            guild_id: 1,
            name: "Dragon Slayer".to_string(),
            leader_id: 10001,
            members: vec![10001, 10002],
            level: 5,
            notice: "Welcome to Dragon Slayer!".to_string(),
        };
        guilds.insert(1, guild);
        
        Self {
            profiles: RwLock::new(profiles),
            guilds: RwLock::new(guilds),
            friend_requests: RwLock::new(Vec::new()),
        }
    }
    
    pub async fn get_profile(&self, player_id: u64) -> Option<PlayerProfile> {
        let profiles = self.profiles.read().await;
        profiles.get(&player_id).cloned()
    }
    
    pub async fn update_profile(&self, profile: PlayerProfile) -> bool {
        let mut profiles = self.profiles.write().await;
        profiles.insert(profile.player_id, profile);
        true
    }
    
    pub async fn add_friend(&self, from: u64, to: u64) -> bool {
        let mut profiles = self.profiles.write().await;
        
        if let Some(profile) = profiles.get_mut(&from) {
            if !profile.friends.contains(&to) {
                profile.friends.push(to);
            }
        }
        
        if let Some(profile) = profiles.get_mut(&to) {
            if !profile.friends.contains(&from) {
                profile.friends.push(from);
            }
        }
        
        true
    }
    
    pub async fn create_guild(&self, name: String, leader_id: u64) -> Guild {
        let guild_id = rand::random::<u64>();
        let guild = Guild {
            guild_id,
            name,
            leader_id,
            members: vec![leader_id],
            level: 1,
            notice: "New guild created!".to_string(),
        };
        
        let mut guilds = self.guilds.write().await;
        guilds.insert(guild_id, guild.clone());
        
        guild
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("🏠 Center Service starting on :20004");
    
    let service = Arc::new(CenterService::new());
    let addr = "0.0.0.0:20004";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ Center Service listening on {}", addr);
    
    loop {
        let (mut socket, _) = listener.accept().await?;
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let _request = String::from_utf8_lossy(&buf[..n]);
            
            let response = serde_json::json!({
                "service": "center",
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
