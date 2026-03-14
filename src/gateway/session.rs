use std::collections::HashMap;
use tokio::sync::RwLock;
use std::net::SocketAddr;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use tracing::info;

#[derive(Debug, Clone)]
pub struct PlayerSession {
    pub session_id: String,
    pub player_id: Option<u64>,
    pub addr: SocketAddr,
    pub connected_at: DateTime<Utc>,
    pub last_active: DateTime<Utc>,
    pub online: bool,
}

pub struct SessionManager {
    sessions: RwLock<HashMap<String, PlayerSession>>,
    player_to_session: RwLock<HashMap<u64, String>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: RwLock::new(HashMap::new()),
            player_to_session: RwLock::new(HashMap::new()),
        }
    }
    
    pub async fn create_session(&self, addr: SocketAddr) -> String {
        let session_id = Uuid::new_v4().to_string();
        let session = PlayerSession {
            session_id: session_id.clone(),
            player_id: None,
            addr,
            connected_at: Utc::now(),
            last_active: Utc::now(),
            online: true,
        };
        
        let mut sessions = self.sessions.write().await;
        sessions.insert(session_id.clone(), session);
        
        info!("Session {} created for {}", session_id, addr);
        
        session_id
    }
    
    pub async fn bind_player(&self, session_id: &str, player_id: u64) {
        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(session_id) {
            session.player_id = Some(player_id);
            session.last_active = Utc::now();
            
            let mut p2s = self.player_to_session.write().await;
            p2s.insert(player_id, session_id.to_string());
            
            info!("Player {} bound to session {}", player_id, session_id);
        }
    }
    
    pub async fn remove_session(&self, session_id: &str) {
        let mut sessions = self.sessions.write().await;
        
        if let Some(session) = sessions.remove(session_id) {
            if let Some(player_id) = session.player_id {
                let mut p2s = self.player_to_session.write().await;
                p2s.remove(&player_id);
            }
            
            info!("Session {} removed", session_id);
        }
    }
    
    pub async fn get_session(&self, session_id: &str) -> Option<PlayerSession> {
        let sessions = self.sessions.read().await;
        sessions.get(session_id).cloned()
    }
    
    pub async fn get_player_session(&self, player_id: u64) -> Option<PlayerSession> {
        let p2s = self.player_to_session.read().await;
        
        if let Some(session_id) = p2s.get(&player_id) {
            let sessions = self.sessions.read().await;
            sessions.get(session_id).cloned()
        } else {
            None
        }
    }
    
    pub async fn online_count(&self) -> usize {
        let sessions = self.sessions.read().await;
        sessions.values().filter(|s| s.online).count()
    }
}
