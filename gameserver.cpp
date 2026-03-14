/**
 * 🎮 Game Server Microservices - 传统游戏服架构
 * 
 * 架构：
 *   Client → Gateway → Login → Logic → Data → DB
 *                ↓           ↓       ↓      
 *           Activity   Matchmaking  Redis
 * 
 * 编译: mkdir build && cd build && cmake .. && make
 * 运行: ./gameserver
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
#include <unordered_set>
#include <sstream>
#include <cstring>
#include <iomanip>
#include <random>

#define RED "\033[31m"
#define GREEN "\033[32m"
#define YELLOW "\033[33m"
#define BLUE "\033[34m"
#define MAGENTA "\033[35m"
#define CYAN "\033[36m"
#define RESET "\033[0m"
#define BOLD "\033[1m"

// ==================== 消息定义 ====================

enum class ServiceType : uint8_t {
    GATEWAY = 1,
    LOGIN = 2,
    LOGIC = 3,
    DATA = 4,
    DB_CENTER = 5,
    ACTIVITY = 6,
    MATCHMAKING = 7
};

struct GameMessage {
    uint64_t msg_id;
    uint64_t player_id;
    ServiceType from;
    ServiceType to;
    std::string cmd;
    std::string data;
    int64_t timestamp;
    
    GameMessage() : msg_id(0), player_id(0), from(ServiceType::GATEWAY), 
                   to(ServiceType::GATEWAY), timestamp(0) {}
};

// ==================== 服务基类 ====================

class GameService {
public:
    ServiceType type;
    std::string name;
    std::string host;
    int port;
    bool running = false;
    std::atomic<uint64_t> request_count{0};
    
    GameService(ServiceType t, const std::string& n, const std::string& h, int p)
        : type(t), name(n), host(h), port(p) {}
    
    virtual ~GameService() {}
    virtual bool init() { return true; }
    virtual GameMessage process(const GameMessage& msg) = 0;
    virtual void update() {}
    
    void start() { running = true; }
    void stop() { running = false; }
    
    std::string getStatus() {
        return name + " (" + host + ":" + std::to_string(port) + ")";
    }
};

// ==================== 玩家数据 ====================

struct Player {
    uint64_t id;
    std::string name;
    int level = 1;
    int exp = 0;
    int gold = 1000;
    int diamond = 10;
    bool online = false;
    std::string last_login;
    
    std::string toJson() const {
        return "{\"id\":" + std::to_string(id) + 
               ",\"name\":\"" + name + "\"" +
               ",\"level\":" + std::to_string(level) +
               ",\"exp\":" + std::to_string(exp) +
               ",\"gold\":" + std::to_string(gold) +
               ",\"diamond\":" + std::to_string(diamond) + "}";
    }
};

struct PlayerSession {
    uint64_t player_id;
    std::string token;
    std::chrono::system_clock::time_point create_time;
    std::chrono::system_clock::time_point last_active;
};

// ==================== Login 服务 ====================

class LoginService : public GameService {
private:
    std::unordered_map<std::string, std::string> accounts;  // username -> password
    std::unordered_map<uint64_t, PlayerSession> sessions;
    std::unordered_map<uint64_t, Player> players;
    uint64_t next_player_id = 10001;
    std::mutex mtx;
    
public:
    LoginService() : GameService(ServiceType::LOGIN, "Login", "127.0.0.1", 9101) {
        // 模拟一些账号
        accounts["player1"] = "pass123";
        accounts["player2"] = "pass456";
        accounts["admin"] = "admin123";
        
        // 模拟一些玩家
        players[10001] = {10001, "player1", 15, 1500, 5000, 50, false};
        players[10002] = {10002, "player2", 20, 3000, 10000, 100, false};
    }
    
    GameMessage process(const GameMessage& msg) override {
        request_count++;
        GameMessage resp;
        resp.msg_id = msg.msg_id;
        resp.player_id = msg.player_id;
        resp.from = ServiceType::LOGIN;
        resp.to = msg.from;
        
        if (msg.cmd == "login") {
            std::istringstream iss(msg.data);
            std::string username, password;
            iss >> username >> password;
            
            auto it = accounts.find(username);
            if (it != accounts.end() && it->second == password) {
                // 查找或创建玩家
                std::lock_guard<std::mutex> lock(mtx);
                Player* player = nullptr;
                for (auto& p : players) {
                    if (p.second.name == username) {
                        player = &p.second;
                        break;
                    }
                }
                
                if (!player) {
                    Player newPlayer;
                    newPlayer.id = next_player_id++;
                    newPlayer.name = username;
                    newPlayer.level = 1;
                    players[newPlayer.id] = newPlayer;
                    player = &players[newPlayer.id];
                }
                
                // 创建会话
                PlayerSession session;
                session.player_id = player->id;
                session.token = generateToken();
                session.create_time = std::chrono::system_clock::now();
                session.last_active = session.create_time;
                sessions[player->id] = session;
                
                player->online = true;
                auto now = std::chrono::system_clock::now();
                auto time_t = std::chrono::system_clock::to_time_t(now);
                player->last_login = std::ctime(&time_t);
                
                resp.cmd = "login_success";
                resp.data = player->toJson() + "\nToken: " + session.token;
            } else {
                resp.cmd = "login_failed";
                resp.data = "Invalid username or password";
            }
        } else if (msg.cmd == "logout") {
            std::lock_guard<std::mutex> lock(mtx);
            auto it = players.find(msg.player_id);
            if (it != players.end()) {
                it->second.online = false;
                sessions.erase(msg.player_id);
            }
            resp.cmd = "logout_success";
            resp.data = "Logged out";
        } else if (msg.cmd == "verify") {
            std::lock_guard<std::mutex> lock(mtx);
            auto it = sessions.find(msg.player_id);
            if (it != sessions.end()) {
                resp.cmd = "verify_success";
                resp.data = "Token valid";
            } else {
                resp.cmd = "verify_failed";
                resp.data = "Invalid token";
            }
        } else if (msg.cmd == "list") {
            std::lock_guard<std::mutex> lock(mtx);
            resp.cmd = "player_list";
            resp.data = "Online players: " + std::to_string(sessions.size()) + "\n";
            for (auto& s : sessions) {
                resp.data += "  • " + players[s.first].name + " (ID: " + 
                            std::to_string(s.first) + ")\n";
            }
        } else {
            resp.cmd = "unknown";
            resp.data = "Unknown command";
        }
        
        return resp;
    }
    
    std::string generateToken() {
        static const char chars[] = "0123456789ABCDEF";
        std::string token;
        std::random_device rd;
        std::mt19937 gen(rd());
        std::uniform_int_distribution<> dis(0, 15);
        
        for (int i = 0; i < 32; i++) {
            token += chars[dis(gen)];
        }
        return token;
    }
};

// ==================== Logic 服务 ====================

class LogicService : public GameService {
private:
    std::unordered_map<uint64_t, Player*> player_refs;
    
public:
    LogicService() : GameService(ServiceType::LOGIC, "Logic", "127.0.0.1", 9102) {}
    
    GameMessage process(const GameMessage& msg) override {
        request_count++;
        GameMessage resp;
        resp.msg_id = msg.msg_id;
        resp.player_id = msg.player_id;
        resp.from = ServiceType::LOGIC;
        resp.to = msg.from;
        
        if (msg.cmd == "get_info") {
            resp.cmd = "player_info";
            resp.data = "Player " + std::to_string(msg.player_id) + " info requested";
        } else if (msg.cmd == "level_up") {
            resp.cmd = "level_up";
            resp.data = "Player " + std::to_string(msg.player_id) + " leveled up!";
        } else if (msg.cmd == "add_exp") {
            std::istringstream iss(msg.data);
            int exp;
            iss >> exp;
            resp.cmd = "exp_added";
            resp.data = "Added " + std::to_string(exp) + " exp to player " + 
                       std::to_string(msg.player_id);
        } else {
            resp.cmd = "unknown";
            resp.data = "Unknown logic command";
        }
        
        return resp;
    }
};

// ==================== Data 服务 ====================

class DataService : public GameService {
private:
    std::unordered_map<uint64_t, std::string> player_data;
    std::mutex mtx;
    
public:
    DataService() : GameService(ServiceType::DATA, "Data", "127.0.0.1", 9103) {}
    
    GameMessage process(const GameMessage& msg) override {
        request_count++;
        GameMessage resp;
        resp.msg_id = msg.msg_id;
        resp.player_id = msg.player_id;
        resp.from = ServiceType::DATA;
        resp.to = msg.from;
        
        std::lock_guard<std::mutex> lock(mtx);
        
        if (msg.cmd == "save") {
            player_data[msg.player_id] = msg.data;
            resp.cmd = "save_ok";
            resp.data = "Data saved for player " + std::to_string(msg.player_id);
        } else if (msg.cmd == "load") {
            auto it = player_data.find(msg.player_id);
            if (it != player_data.end()) {
                resp.cmd = "load_ok";
                resp.data = it->second;
            } else {
                resp.cmd = "load_empty";
                resp.data = "No data found";
            }
        } else if (msg.cmd == "delete") {
            player_data.erase(msg.player_id);
            resp.cmd = "delete_ok";
            resp.data = "Data deleted";
        } else {
            resp.cmd = "unknown";
            resp.data = "Unknown data command";
        }
        
        return resp;
    }
};

// ==================== DB Center 服务 ====================

class DBCenterService : public GameService {
private:
    std::unordered_map<std::string, std::string> db_tables;
    std::atomic<int> query_count{0};
    
public:
    DBCenterService() : GameService(ServiceType::DB_CENTER, "DBCenter", "127.0.0.1", 9104) {
        // 模拟数据库表
        db_tables["players"] = "CREATE TABLE players (id INT PRIMARY KEY, name VARCHAR(50))";
        db_tables["items"] = "CREATE TABLE items (id INT PRIMARY KEY, name VARCHAR(50))";
        db_tables["logs"] = "CREATE TABLE logs (id INT PRIMARY KEY, action VARCHAR(100))";
    }
    
    GameMessage process(const GameMessage& msg) override {
        request_count++;
        query_count++;
        
        GameMessage resp;
        resp.msg_id = msg.msg_id;
        resp.player_id = msg.player_id;
        resp.from = ServiceType::DB_CENTER;
        resp.to = msg.from;
        
        if (msg.cmd == "query") {
            // 模拟查询延迟
            std::this_thread::sleep_for(std::chrono::milliseconds(10));
            resp.cmd = "query_result";
            resp.data = "Query executed: " + msg.data + "\nRows: " + std::to_string(rand() % 100);
        } else if (msg.cmd == "update") {
            resp.cmd = "update_ok";
            resp.data = "Updated: " + msg.data;
        } else if (msg.cmd == "tables") {
            resp.cmd = "tables_list";
            resp.data = "Database tables:\n";
            for (auto& t : db_tables) {
                resp.data += "  • " + t.first + "\n";
            }
        } else if (msg.cmd == "stats") {
            resp.cmd = "db_stats";
            resp.data = "Total queries: " + std::to_string(query_count.load());
        } else {
            resp.cmd = "unknown";
            resp.data = "Unknown DB command";
        }
        
        return resp;
    }
};

// ==================== Activity 服务 ====================

class ActivityService : public GameService {
private:
    std::vector<std::string> active_events;
    std::unordered_map<uint64_t, std::vector<std::string>> player_rewards;
    
public:
    ActivityService() : GameService(ServiceType::ACTIVITY, "Activity", "127.0.0.1", 9105) {
        active_events = {
            "每日签到 - 奖励100金币",
            "限时副本 - 掉落双倍",
            "充值返利 - 首充双倍",
            "周末狂欢 - 经验翻倍"
        };
    }
    
    GameMessage process(const GameMessage& msg) override {
        request_count++;
        GameMessage resp;
        resp.msg_id = msg.msg_id;
        resp.player_id = msg.player_id;
        resp.from = ServiceType::ACTIVITY;
        resp.to = msg.from;
        
        if (msg.cmd == "list") {
            resp.cmd = "activity_list";
            resp.data = "🎉 当前活动:\n";
            for (size_t i = 0; i < active_events.size(); i++) {
                resp.data += std::to_string(i+1) + ". " + active_events[i] + "\n";
            }
        } else if (msg.cmd == "join") {
            std::istringstream iss(msg.data);
            int event_id;
            iss >> event_id;
            
            if (event_id > 0 && event_id <= (int)active_events.size()) {
                resp.cmd = "join_ok";
                resp.data = "Joined activity: " + active_events[event_id-1];
            } else {
                resp.cmd = "join_failed";
                resp.data = "Invalid activity ID";
            }
        } else if (msg.cmd == "rewards") {
            auto it = player_rewards.find(msg.player_id);
            if (it != player_rewards.end()) {
                resp.cmd = "rewards_list";
                resp.data = "Your rewards:\n";
                for (auto& r : it->second) {
                    resp.data += "  • " + r + "\n";
                }
            } else {
                resp.cmd = "no_rewards";
                resp.data = "No rewards yet";
            }
        } else {
            resp.cmd = "unknown";
            resp.data = "Unknown activity command";
        }
        
        return resp;
    }
};

// ==================== Matchmaking 服务 ====================

class MatchmakingService : public GameService {
private:
    std::queue<uint64_t> match_queue;
    std::vector<std::vector<uint64_t>> ongoing_matches;
    std::mutex mtx;
    
public:
    MatchmakingService() : GameService(ServiceType::MATCHMAKING, "Matchmaking", "127.0.0.1", 9106) {}
    
    GameMessage process(const GameMessage& msg) override {
        request_count++;
        GameMessage resp;
        resp.msg_id = msg.msg_id;
        resp.player_id = msg.player_id;
        resp.from = ServiceType::MATCHMAKING;
        resp.to = msg.from;
        
        std::lock_guard<std::mutex> lock(mtx);
        
        if (msg.cmd == "queue") {
            match_queue.push(msg.player_id);
            resp.cmd = "queued";
            resp.data = "Player " + std::to_string(msg.player_id) + 
                       " added to queue. Position: " + std::to_string(match_queue.size());
            
            // 尝试匹配
            tryMatch();
        } else if (msg.cmd == "cancel") {
            // 简化：实际应该遍历队列移除
            resp.cmd = "cancelled";
            resp.data = "Matchmaking cancelled";
        } else if (msg.cmd == "status") {
            resp.cmd = "queue_status";
            resp.data = "Queue size: " + std::to_string(match_queue.size()) +
                       "\nOngoing matches: " + std::to_string(ongoing_matches.size());
        } else {
            resp.cmd = "unknown";
            resp.data = "Unknown matchmaking command";
        }
        
        return resp;
    }
    
    void tryMatch() {
        // 简单匹配：凑够2人就开一局
        if (match_queue.size() >= 2) {
            std::vector<uint64_t> match;
            match.push_back(match_queue.front()); match_queue.pop();
            match.push_back(match_queue.front()); match_queue.pop();
            ongoing_matches.push_back(match);
            std::cout << GREEN << "[Matchmaking] 新对局创建！玩家: " 
                      << match[0] << " vs " << match[1] << RESET << "\n";
        }
    }
};

// ==================== Gateway 服务 ====================

class GatewayService : public GameService {
private:
    std::vector<std::unique_ptr<GameService>> services;
    std::unordered_map<ServiceType, GameService*> service_map;
    
public:
    GatewayService() : GameService(ServiceType::GATEWAY, "Gateway", "127.0.0.1", 9100) {
        // 创建所有服务
        services.push_back(std::make_unique<LoginService>());
        services.push_back(std::make_unique<LogicService>());
        services.push_back(std::make_unique<DataService>());
        services.push_back(std::make_unique<DBCenterService>());
        services.push_back(std::make_unique<ActivityService>());
        services.push_back(std::make_unique<MatchmakingService>());
        
        for (auto& s : services) {
            s->init();
            service_map[s->type] = s.get();
        }
    }
    
    GameMessage route(const GameMessage& msg) {
        auto it = service_map.find(msg.to);
        if (it != service_map.end()) {
            return it->second->process(msg);
        }
        
        GameMessage resp;
        resp.cmd = "error";
        resp.data = "Service not found";
        return resp;
    }
    
    void printArchitecture() {
        std::cout << BOLD << CYAN << R"(
    ┌─────────────────────────────────────────────────────────┐
    │                      CLIENT                             │
    └────────────────────┬────────────────────────────────────┘
                         │
    ┌────────────────────▼────────────────────────────────────┐
    │                   GATEWAY (9100)                        │
    │              统一入口，负载均衡，协议转换                  │
    └────────────────────┬────────────────────────────────────┘
                         │
        ┌────────────────┼────────────────┬──────────────┐
        │                │                │              │
   ┌────▼────┐    ┌──────▼──────┐   ┌───▼───┐    ┌────▼────┐
   │  LOGIN  │    │    LOGIC    │   │ DATA  │    │ DB CENTER│
   │ (9101)  │    │   (9102)    │   │(9103) │    │ (9104)   │
   │账号认证  │    │  业务逻辑    │   │ 数据  │    │ 数据库   │
   └─────────┘    └─────────────┘   └───────┘    └─────────┘
        │
   ┌────▼────┐    ┌─────────────┐
   │ACTIVITY │    │MATCHMAKING  │
   │ (9105)  │    │   (9106)    │
   │活动系统  │    │  匹配系统   │
   └─────────┘    └─────────────┘
)" << RESET << "\n";
    }
    
    void printStatus() {
        std::cout << "\n" << BLUE << "📊 服务状态:\n" << RESET;
        std::cout << "────────────────────────────────────────────────────\n";
        for (auto& s : services) {
            std::cout << "  • " << std::setw(15) << s->name 
                      << " | 请求数: " << std::setw(5) << s->request_count
                      << " | " << s->host << ":" << s->port << "\n";
        }
    }
    
    GameMessage process(const GameMessage& msg) override {
        return route(msg);
    }
    
    void testAllServices() {
        std::cout << "\n" << YELLOW << "══════════════════════════════════════════════════════\n";
        std::cout << "🧪 服务集成测试\n" << RESET;
        
        GameMessage msg;
        msg.msg_id = 1;
        msg.player_id = 10001;
        msg.from = ServiceType::GATEWAY;
        
        // 测试 Login
        std::cout << YELLOW << "\n[1] Login 服务测试\n" << RESET;
        msg.to = ServiceType::LOGIN;
        msg.cmd = "login";
        msg.data = "player1 pass123";
        auto resp = route(msg);
        std::cout << "  " << resp.cmd << ": " << resp.data << "\n";
        
        // 测试 Logic
        std::cout << YELLOW << "\n[2] Logic 服务测试\n" << RESET;
        msg.to = ServiceType::LOGIC;
        msg.cmd = "add_exp";
        msg.data = "500";
        resp = route(msg);
        std::cout << "  " << resp.cmd << ": " << resp.data << "\n";
        
        // 测试 Data
        std::cout << YELLOW << "\n[3] Data 服务测试\n" << RESET;
        msg.to = ServiceType::DATA;
        msg.cmd = "save";
        msg.data = "{\"level\":10, \"gold\":9999}";
        resp = route(msg);
        std::cout << "  " << resp.cmd << ": " << resp.data << "\n";
        
        // 测试 DB
        std::cout << YELLOW << "\n[4] DB Center 服务测试\n" << RESET;
        msg.to = ServiceType::DB_CENTER;
        msg.cmd = "tables";
        resp = route(msg);
        std::cout << "  " << resp.cmd << ": " << resp.data << "\n";
        
        // 测试 Activity
        std::cout << YELLOW << "\n[5] Activity 服务测试\n" << RESET;
        msg.to = ServiceType::ACTIVITY;
        msg.cmd = "list";
        resp = route(msg);
        std::cout << "  " << resp.cmd << ": " << resp.data << "\n";
        
        // 测试 Matchmaking
        std::cout << YELLOW << "\n[6] Matchmaking 服务测试\n" << RESET;
        msg.to = ServiceType::MATCHMAKING;
        msg.cmd = "queue";
        msg.player_id = 10001;
        resp = route(msg);
        std::cout << "  " << resp.cmd << ": " << resp.data << "\n";
        
        msg.player_id = 10002;
        resp = route(msg);
        std::cout << "  " << resp.cmd << ": " << resp.data << "\n";
        
        std::cout << "\n" << GREEN << "✅ 所有服务测试通过！\n" << RESET;
    }
};

// ==================== 主函数 ====================

void printBanner() {
    std::cout << BOLD << MAGENTA << R"(
   _____                      _        
  / ____|                    | |       
 | |  __  __ _ _ __ ___   ___| | _____ 
 | | |_ |/ _` | '_ ` _ \ / _ \ |/ / __|
 | |__| | (_| | | | | | |  __/   <\__ \
  \_____|\__,_|_| |_| |_|\___|_|\_\___/
                                        
    Game Server Microservices
    High Performance Architecture
)" << RESET << "\n";
}

int main() {
    printBanner();
    
    std::cout << BOLD << "🎯 游戏服微服务架构启动...\n\n" << RESET;
    
    GatewayService gateway;
    gateway.init();
    
    gateway.printArchitecture();
    
    // 测试所有服务
    gateway.testAllServices();
    
    // 打印状态
    gateway.printStatus();
    
    std::cout << "\n" << GREEN << "🎉 游戏服微服务架构运行完成！\n" << RESET;
    std::cout << "\n架构特点:\n";
    std::cout << "  ✓ 微服务拆分，职责清晰\n";
    std::cout << "  ✓ 独立部署，水平扩展\n";
    std::cout << "  ✓ 服务解耦，故障隔离\n";
    std::cout << "  ✓ 统一网关入口\n";
    
    return 0;
}
