use std::net::TcpListener;
use std::os::fd::AsRawFd;
use std::io;
use io_uring::{IoUring, opcode, types};
use bytes::{BytesMut, BufMut};
use tracing::{info, error, debug};
use serde::{Deserialize, Serialize};

/// AI Agent Gateway with io_uring
/// High-performance async gateway for routing requests to AI services

mod server;
mod router;

use server::IoUringServer;
use router::ServiceRouter;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRequest {
    pub session_id: String,
    pub agent_id: String,
    pub message: String,
    pub tools: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub session_id: String,
    pub agent_id: String,
    pub response: String,
    pub status: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("🚀 AI Agent Gateway starting...");
    
    let gateway = IoUringGateway::new("0.0.0.0:8080").await?;
    gateway.run().await
}

pub struct IoUringGateway {
    addr: String,
    router: ServiceRouter,
}

impl IoUringGateway {
    pub async fn new(addr: &str) -> anyhow::Result<Self> {
        info!("Initializing io_uring gateway on {}", addr);
        
        Ok(Self {
            addr: addr.to_string(),
            router: ServiceRouter::new(),
        })
    }
    
    pub async fn run(self) -> anyhow::Result<()> {
        let listener = TcpListener::bind(&self.addr)?;
        listener.set_nonblocking(true)?;
        
        info!("✅ Gateway listening on {}", self.addr);
        info!("📝 Routes:");
        info!("   POST /v1/chat/completions -> LLM Service");
        info!("   POST /v1/agents/invoke   -> Agent Service");
        info!("   POST /v1/tools/call      -> Tool Service");
        info!("   POST /v1/memory/query    -> Memory Service");
        
        // For production, use tokio-uring or monoio for full async io_uring
        // This is a simplified version using standard tokio
        let server = IoUringServer::new(listener, self.router);
        server.run().await
    }
}
