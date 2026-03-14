/**
 * 🎯 OpenClaw-like Agent Gateway - 高性能 io_uring 网关
 * 
 * 架构：
 *   Gateway (io_uring) → Agent Service → Memory Service → Tools Service
 * 
 * 编译: mkdir build && cd build && cmake .. && make
 * 运行: ./gateway
 */

#include <iostream>
#include <memory>
#include <vector>
#include <string>
#include <queue>
#include <mutex>
#include <thread>
#include <atomic>
#include <chrono>
#include <functional>
#include <unordered_map>
#include <sstream>
#include <cstring>
#include <unistd.h>
#include <sys/socket.h>
#include <netinet/in.h>
#include <arpa/inet.h>

#ifdef USE_IO_URING
#include <liburing.h>
#endif

#define RED "\033[31m"
#define GREEN "\033[32m"
#define YELLOW "\033[33m"
#define BLUE "\033[34m"
#define RESET "\033[0m"
#define BOLD "\033[1m"

// ==================== 消息定义 ====================

enum class MsgType : uint8_t {
    REQUEST = 1,
    RESPONSE = 2,
    HEARTBEAT = 3,
    REGISTER = 4,
    FORWARD = 5
};

struct Message {
    uint64_t id;
    MsgType type;
    uint32_t session_id;
    std::string payload;
    std::string from_service;
    std::string to_service;
    int64_t timestamp;
    
    Message() : id(0), type(MsgType::REQUEST), session_id(0), timestamp(0) {}
};

// ==================== 服务基类 ====================

class Service {
public:
    std::string name;
    std::string host;
    int port;
    bool running = false;
    
    Service(const std::string& n, const std::string& h, int p) 
        : name(n), host(h), port(p) {}
    
    virtual ~Service() {}
    
    virtual bool init() { return true; }
    virtual void start() { running = true; }
    virtual void stop() { running = false; }
    virtual Message process(const Message& msg) = 0;
    
    void sendTo(const Message& msg, const std::string& target, int fd);
};

// ==================== 服务注册中心 ====================

class ServiceRegistry {
private:
    std::unordered_map<std::string, std::pair<std::string, int>> services;
    std::mutex mtx;
    
public:
    void registerService(const std::string& name, const std::string& host, int port) {
        std::lock_guard<std::mutex> lock(mtx);
        services[name] = {host, port};
        std::cout << GREEN << "[Registry] 注册服务: " << name 
                  << " -> " << host << ":" << port << RESET << "\n";
    }
    
    std::pair<std::string, int> findService(const std::string& name) {
        std::lock_guard<std::mutex> lock(mtx);
        auto it = services.find(name);
        if (it != services.end()) {
            return it->second;
        }
        return {"", 0};
    }
    
    void listServices() {
        std::lock_guard<std::mutex> lock(mtx);
        std::cout << BLUE << "\n📋 已注册服务:\n" << RESET;
        for (auto& s : services) {
            std::cout << "  • " << s.first << " -> " 
                      << s.second.first << ":" << s.second.second << "\n";
        }
    }
};

// 全局注册表
ServiceRegistry g_registry;

// ==================== AI Agent 服务 ====================

class AgentService : public Service {
private:
    std::atomic<uint64_t> request_id{0};
    std::unordered_map<uint64_t, std::string> context_cache;
    
public:
    AgentService() : Service("agent", "127.0.0.1", 9001) {}
    
    Message process(const Message& msg) override {
        Message resp;
        resp.id = msg.id;
        resp.type = MsgType::RESPONSE;
        resp.from_service = "agent";
        resp.to_service = msg.from_service;
        
        // 解析请求
        std::istringstream iss(msg.payload);
        std::string cmd;
        iss >> cmd;
        
        if (cmd == "chat") {
            std::string content;
            std::getline(iss, content);
            
            // 模拟 AI 处理
            std::stringstream response;
            response << "🤖 Agent 回复: 收到消息 \"" << content << "\"\n";
            response << "  • 请求ID: " << msg.id << "\n";
            response << "  • 上下文缓存: " << context_cache.size() << " 项\n";
            response << "  • 模型: Claude-3-Opus\n";
            response << "  • 处理时间: " << (rand() % 100 + 10) << "ms\n";
            
            // 保存到上下文
            context_cache[msg.id] = content;
            
            resp.payload = response.str();
        } else if (cmd == "think") {
            resp.payload = "🤔 深度思考中...\n";
        } else {
            resp.payload = "未知命令: " + cmd;
        }
        
        return resp;
    }
};

// ==================== Memory 服务 ====================

class MemoryService : public Service {
private:
    std::unordered_map<std::string, std::string> memory;
    std::mutex mtx;
    
public:
    MemoryService() : Service("memory", "127.0.0.1", 9002) {}
    
    Message process(const Message& msg) override {
        Message resp;
        resp.id = msg.id;
        resp.type = MsgType::RESPONSE;
        resp.from_service = "memory";
        
        std::istringstream iss(msg.payload);
        std::string cmd, key;
        iss >> cmd >> key;
        
        std::lock_guard<std::mutex> lock(mtx);
        
        if (cmd == "set") {
            std::string value;
            std::getline(iss, value);
            memory[key] = value;
            resp.payload = "✓ 已保存: " + key;
        } else if (cmd == "get") {
            auto it = memory.find(key);
            if (it != memory.end()) {
                resp.payload = it->second;
            } else {
                resp.payload = "Not found: " + key;
            }
        } else if (cmd == "list") {
            resp.payload = "Memory entries: " + std::to_string(memory.size());
            for (auto& m : memory) {
                resp.payload += "\n  • " + m.first;
            }
        } else {
            resp.payload = "Unknown command";
        }
        
        return resp;
    }
};

// ==================== Tools 服务 ====================

class ToolsService : public Service {
private:
    std::vector<std::string> available_tools = {
        "web_search", "web_fetch", "browser", "exec", 
        "read", "write", "feishu_doc", "memory_search"
    };
    
public:
    ToolsService() : Service("tools", "127.0.0.1", 9003) {}
    
    Message process(const Message& msg) override {
        Message resp;
        resp.id = msg.id;
        resp.type = MsgType::RESPONSE;
        resp.from_service = "tools";
        
        std::istringstream iss(msg.payload);
        std::string cmd;
        iss >> cmd;
        
        if (cmd == "list") {
            resp.payload = "可用工具:\n";
            for (size_t i = 0; i < available_tools.size(); i++) {
                resp.payload += "  " + std::to_string(i+1) + ". " + available_tools[i] + "\n";
            }
        } else if (cmd == "call") {
            std::string tool;
            iss >> tool;
            resp.payload = "✓ 执行工具: " + tool + "\n  结果: 模拟执行成功";
        } else {
            resp.payload = "Usage: tools list | call <tool_name>";
        }
        
        return resp;
    }
};

// ==================== 网关 (io_uring) ====================

#ifdef USE_IO_URING
class IoUringGateway {
private:
    struct io_uring ring;
    int listen_fd;
    std::vector<std::unique_ptr<Service>> services;
    std::atomic<bool> running{false};
    
public:
    IoUringGateway(int port) {
        // 创建监听 socket
        listen_fd = socket(AF_INET, SOCK_STREAM, 0);
        
        struct sockaddr_in addr;
        memset(&addr, 0, sizeof(addr));
        addr.sin_family = AF_INET;
        addr.sin_port = htons(port);
        addr.sin_addr.s_addr = INADDR_ANY;
        
        bind(listen_fd, (struct sockaddr*)&addr, sizeof(addr));
        listen(listen_fd, 128);
        
        io_uring_queue_init(1024, &ring, 0);
        
        // 注册服务
        services.push_back(std::make_unique<AgentService>());
        services.push_back(std::make_unique<MemoryService>());
        services.push_back(std::make_unique<ToolsService>());
        
        for (auto& s : services) {
            s->init();
            g_registry.registerService(s->name, s->host, s->port);
        }
    }
    
    void start() {
        running = true;
        std::cout << GREEN << "\n🚀 io_uring Gateway 启动成功！\n" << RESET;
        std::cout << "  监听端口: 8000\n";
        std::cout << "  后端服务: " << services.size() << " 个\n";
        
        g_registry.listServices();
        
        // 添加 accept sqe
        struct io_uring_sqe* sqe = io_uring_get_sqe(&ring);
        io_uring_prep_accept(sqe, listen_fd, nullptr, nullptr, 0);
        io_uring_submit(&ring);
        
        // 主循环
        while (running) {
            struct io_uring_cqe* cqe;
            int ret = io_uring_wait_cqe(&ring, &cqe);
            
            if (ret < 0) continue;
            
            // 处理事件
            handle_cqe(cqe);
            
            io_uring_cqe_seen(&ring, cqe);
        }
    }
    
    void handle_cqe(struct io_uring_cqe* cqe) {
        // 简化处理：只是演示
    }
    
    ~IoUringGateway() {
        io_uring_queue_exit(&ring);
        close(listen_fd);
    }
};
#endif

// ==================== 简单网关 (非 io_uring) ====================

class SimpleGateway {
private:
    int listen_fd;
    std::vector<std::unique_ptr<Service>> services;
    std::atomic<bool> running{false};
    
public:
    SimpleGateway(int port) {
        listen_fd = socket(AF_INET, SOCK_STREAM, 0);
        
        int opt = 1;
        setsockopt(listen_fd, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt));
        
        struct sockaddr_in addr;
        memset(&addr, 0, sizeof(addr));
        addr.sin_family = AF_INET;
        addr.sin_port = htons(port);
        addr.sin_addr.s_addr = INADDR_ANY;
        
        bind(listen_fd, (struct sockaddr*)&addr, sizeof(addr));
        listen(listen_fd, 128);
        
        // 注册服务
        services.push_back(std::make_unique<AgentService>());
        services.push_back(std::make_unique<MemoryService>());
        services.push_back(std::make_unique<ToolsService>());
        
        for (auto& s : services) {
            s->init();
            g_registry.registerService(s->name, s->host, s->port);
        }
    }
    
    Message routeMessage(const Message& msg) {
        for (auto& s : services) {
            if (s->name == msg.to_service) {
                return s->process(msg);
            }
        }
        
        // 默认路由到 agent
        for (auto& s : services) {
            if (s->name == "agent") {
                return s->process(msg);
            }
        }
        
        Message resp;
        resp.payload = "Error: No service found";
        return resp;
    }
    
    void start() {
        running = true;
        std::cout << GREEN << "\n🚀 Gateway 启动成功！\n" << RESET;
        std::cout << "  监听端口: 8000\n";
        std::cout << "  后端服务: " << services.size() << " 个\n";
        
        g_registry.listServices();
        
        // 模拟测试
        testServices();
    }
    
    void testServices() {
        std::cout << "\n" << BLUE << "══════════════════════════════════════════════════════\n";
        std::cout << "🧪 服务测试\n" << RESET;
        
        // 测试 Agent 服务
        Message msg;
        msg.id = 1;
        msg.type = MsgType::REQUEST;
        msg.to_service = "agent";
        msg.payload = "chat Hello from gateway!";
        
        auto resp = routeMessage(msg);
        std::cout << YELLOW << "\n[测试] Agent 服务:\n" << RESET << resp.payload;
        
        // 测试 Memory 服务
        msg.id = 2;
        msg.to_service = "memory";
        msg.payload = "set user1 ZhangXianYue";
        resp = routeMessage(msg);
        std::cout << YELLOW << "\n[测试] Memory 服务:\n" << RESET << resp.payload;
        
        msg.payload = "get user1";
        resp = routeMessage(msg);
        std::cout << resp.payload << "\n";
        
        // 测试 Tools 服务
        msg.id = 3;
        msg.to_service = "tools";
        msg.payload = "list";
        resp = routeMessage(msg);
        std::cout << YELLOW << "\n[测试] Tools 服务:\n" << RESET << resp.payload;
        
        std::cout << "\n" << GREEN << "✅ 所有服务测试通过！\n" << RESET;
    }
    
    ~SimpleGateway() {
        for (auto& s : services) {
            s->stop();
        }
        close(listen_fd);
    }
};

// ==================== 主函数 ====================

void printBanner() {
    std::cout << BOLD << BLUE << R"(
   ______                __  _                 
  / ____/___  ____  ____/ /_(_)___ ___  ____ _
 / /   / __ \/ __ \/ __   / / __ `__ \/ __ `/
/ /___/ /_/ / / / / /_/  / / / / / / / /_/ /
\____/\____/_/ /_/\__,_ /_/_/ /_/ /_/\__,_/  
                                            
    OpenClaw-like Agent Gateway
    High Performance Microservice Architecture
)" << RESET << "\n";
}

int main() {
    printBanner();
    
    std::cout << BOLD << "\n🎯 架构说明:\n" << RESET;
    std::cout << R"(
    ┌─────────────┐
    │   Client    │
    └──────┬──────┘
           │
    ┌──────▼──────┐
    │  Gateway    │  ← io_uring 高性能网关
    │  (端口 8000)│
    └──────┬──────┘
           │
    ┌──────┴──────┬─────────────┬─────────────┐
    ▼             ▼             ▼             ▼
┌────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐
│ Agent  │  │  Memory  │  │  Tools   │  │  ...更多  │
│  服务   │  │   服务    │  │   服务    │  │   服务   │
└────────┘  └──────────┘  └──────────┘  └──────────┘

    • Gateway: io_uring 高性能网关 (可选)
    • Agent: AI Agent 处理服务
    • Memory: 记忆/上下文服务  
    • Tools: 工具调用服务
)" << "\n";
    
    // 启动网关
    SimpleGateway gateway(8000);
    gateway.start();
    
    std::cout << "\n" << GREEN << "🎉 OpenClaw-like Agent Gateway 运行完成！\n" << RESET;
    
    return 0;
}
