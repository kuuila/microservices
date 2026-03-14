use std::io::{Read, Write};
use std::net::TcpStream;

/// Test client for Game Server

fn main() {
    println!("🎮 Game Server Test Client");
    println!("==========================");
    println!();
    
    // Test Gateway
    println!("Testing Gateway (20000)...");
    match TcpStream::connect("127.0.0.1:20000") {
        Ok(mut stream) => {
            println!("  ✅ Gateway connected!");
            
            // Send test packet
            let packet = [0xE9, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
            stream.write_all(&packet).unwrap();
            
            let mut buf = [0u8; 1024];
            match stream.read(&mut buf) {
                Ok(n) => println!("  Received {} bytes", n),
                Err(e) => println!("  Read error: {}", e),
            }
        }
        Err(e) => println!("  ❌ Connection failed: {}", e),
    }
    
    println!();
    
    // Test Login Service
    println!("Testing Login Service (20100)...");
    test_http_service("Login", 20100);
    
    // Test Logic Service
    println!("Testing Logic Service (20001)...");
    test_http_service("Logic", 20001);
    
    // Test Data Service
    println!("Testing Data Service (20002)...");
    test_http_service("Data", 20002);
    
    // Test DB Service
    println!("Testing DB Service (20003)...");
    test_http_service("DB", 20003);
    
    // Test Center Service
    println!("Testing Center Service (20004)...");
    test_http_service("Center", 20004);
    
    // Test Event Service
    println!("Testing Event Service (20005)...");
    test_http_service("Event", 20005);
    
    println!();
    println!("✅ Test complete!");
}

fn test_http_service(name: &str, port: u16) {
    let url = format!("http://127.0.0.1:{}/health", port);
    
    match reqwest::blocking::get(&url) {
        Ok(resp) => {
            println!("  ✅ {} Service: {}", name, resp.status());
        }
        Err(e) => {
            println!("  ❌ {} Service: {}", name, e);
        }
    }
}
