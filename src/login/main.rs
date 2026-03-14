use tokio::sync::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use tracing::info;
use uuid::Uuid;

/// Login Service - Handles player authentication

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub device_id: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub success: bool,
    pub player_id: Option<u64>,
    pub token: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub email: String,
}

pub struct LoginService {
    // In production, use database
    accounts: RwLock<HashMap<String, Account>>,
    tokens: RwLock<HashMap<String, u64>>, // token -> player_id
}

#[derive(Debug, Clone)]
pub struct Account {
    pub player_id: u64,
    pub username: String,
    pub password_hash: String,
    pub email: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_login: chrono::DateTime<chrono::Utc>,
}

impl LoginService {
    pub fn new() -> Self {
        info!("🔐 Initializing Login Service");
        Self {
            accounts: RwLock::new(HashMap::new()),
            tokens: RwLock::new(HashMap::new()),
        }
    }
    
    pub async fn login(&self, request: LoginRequest) -> LoginResponse {
        info!("Login attempt for user: {}", request.username);
        
        let accounts = self.accounts.read().await;
        
        if let Some(account) = accounts.get(&request.username) {
            // In production, verify password hash
            if account.password_hash == request.password {
                let token = Uuid::new_v4().to_string();
                
                let mut tokens = self.tokens.write().await;
                tokens.insert(token.clone(), account.player_id);
                
                info!("✅ Login successful for player {}", account.player_id);
                
                LoginResponse {
                    success: true,
                    player_id: Some(account.player_id),
                    token: Some(token),
                    error: None,
                }
            } else {
                LoginResponse {
                    success: false,
                    player_id: None,
                    token: None,
                    error: Some("Invalid password".to_string()),
                }
            }
        } else {
            LoginResponse {
                success: false,
                player_id: None,
                token: None,
                error: Some("User not found".to_string()),
            }
        }
    }
    
    pub async fn register(&self, request: RegisterRequest) -> LoginResponse {
        info!("Register attempt for user: {}", request.username);
        
        let mut accounts = self.accounts.write().await;
        
        if accounts.contains_key(&request.username) {
            return LoginResponse {
                success: false,
                player_id: None,
                token: None,
                error: Some("Username already exists".to_string()),
            };
        }
        
        let player_id = rand::random::<u64>();
        let account = Account {
            player_id,
            username: request.username.clone(),
            password_hash: request.password,
            email: request.email,
            created_at: chrono::Utc::now(),
            last_login: chrono::Utc::now(),
        };
        
        accounts.insert(request.username, account);
        
        let token = Uuid::new_v4().to_string();
        let mut tokens = self.tokens.write().await;
        tokens.insert(token.clone(), player_id);
        
        info!("✅ Registration successful for player {}", player_id);
        
        LoginResponse {
            success: true,
            player_id: Some(player_id),
            token: Some(token),
            error: None,
        }
    }
    
    pub async fn verify_token(&self, token: &str) -> Option<u64> {
        let tokens = self.tokens.read().await;
        tokens.get(token).copied()
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("🔐 Login Service starting on :20100");
    
    let service = Arc::new(LoginService::new());
    
    let addr = "0.0.0.0:20100";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    info!("✅ Login Service listening on {}", addr);
    
    loop {
        let (mut socket, _) = listener.accept().await?;
        let service = service.clone();
        
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            
            let mut buf = [0u8; 4096];
            let n = socket.read(&mut buf).await.unwrap();
            let request = String::from_utf8_lossy(&buf[..n]);
            
            let response = if request.contains("/health") {
                serde_json::json!({"status": "ok", "service": "login"}).to_string()
            } else if request.contains("register") {
                let req = RegisterRequest {
                    username: "test".to_string(),
                    password: "123456".to_string(),
                    email: "test@test.com".to_string(),
                };
                let resp = service.register(req).await;
                serde_json::to_string(&resp).unwrap_or_default()
            } else {
                let req = LoginRequest {
                    username: "test".to_string(),
                    password: "123456".to_string(),
                    device_id: "device1".to_string(),
                    version: "1.0".to_string(),
                };
                let resp = service.login(req).await;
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
