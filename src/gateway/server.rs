use std::net::TcpListener;
use std::io;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error, debug};
use bytes::{BytesMut, BufMut};
use crate::router::ServiceRouter;

pub struct IoUringServer {
    listener: TcpListener,
    router: ServiceRouter,
}

impl IoUringServer {
    pub fn new(listener: TcpListener, router: ServiceRouter) -> Self {
        Self { listener, router }
    }
    
    pub async fn run(self) -> anyhow::Result<()> {
        let router = Arc::new(RwLock::new(self.router));
        
        loop {
            match self.listener.accept() {
                Ok((stream, addr)) => {
                    let router = router.clone();
                    tokio::spawn(async move {
                        if let Err(e) = Self::handle_connection(stream, router).await {
                            error!("Connection error: {}", e);
                        }
                    });
                }
                Err(e) => {
                    error!("Accept error: {}", e);
                }
            }
        }
    }
    
    async fn handle_connection(
        stream: std::net::TcpStream, 
        router: Arc<RwLock<ServiceRouter>>
    ) -> anyhow::Result<()> {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        
        let mut stream = stream;
        let mut buf = [0u8; 4096];
        
        loop {
            let n = stream.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            
            let request = String::from_utf8_lossy(&buf[..n]);
            debug!("Received: {} bytes", n);
            
            let router = router.read().await;
            let response = router.route(&request).await;
            
            stream.write_all(response.as_bytes()).await?;
        }
        
        Ok(())
    }
}
