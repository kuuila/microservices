# AI Agent Microservice Architecture

高性能 AI Agent 微服务架构，使用 io_uring 的高性能网关。

## 架构图

```
                    ┌─────────────┐
                    │   Client    │
                    └──────┬──────┘
                           │
                    ┌──────▼──────┐
                    │  io_uring   │
                    │  Gateway    │  ← 端口 8080
                    └──────┬──────┘
                           │
           ┌───────────────┼───────────────┐
           │               │               │
    ┌──────▼──────┐ ┌──────▼──────┐ ┌──────▼──────┐
    │ LLM Service │ │Agent Service│ │ Tool Service│
    │   :8081     │ │   :8082     │ │   :8083     │
    └─────────────┘ └─────────────┘ └─────────────┘
                           │
                    ┌──────▼──────┐
                    │Memory Service│
                    │   :8084     │
                    └─────────────┘
```

## 服务说明

| 服务 | 端口 | 功能 |
|------|------|------|
| Gateway | 8080 | io_uring 高性能网关，路由请求 |
| LLM Service | 8081 | 大语言模型交互服务 |
| Agent Service | 8082 | Agent 编排服务 (ReAct 模式) |
| Tool Service | 8083 | 工具调用执行服务 |
| Memory Service | 8084 | 记忆管理服务 (短期+长期) |

## 快速开始

### 编译

```bash
cd ai-agent-microservice
cargo build --release
```

### 运行

```bash
# 启动所有服务
./run.sh
```

或分别启动：
```bash
# 终端1
cargo run --bin gateway

# 终端2
cargo run --bin llm-service

# 终端3
cargo run --bin agent-service

# 终端4
cargo run --bin tool-service

# 终端5
cargo run --bin memory-service
```

### 测试

```bash
curl http://localhost:8081/health
curl http://localhost:8082/health
curl http://localhost:8083/health
curl http://localhost:8084/health
```

## API 路由

| 方法 | 路径 | 目标服务 |
|------|------|----------|
| POST | /v1/chat/completions | LLM Service |
| POST | /v1/agents/invoke | Agent Service |
| POST | /v1/tools/call | Tool Service |
| POST | /v1/memory/query | Memory Service |

## 技术栈

- **Rust** - 高性能系统语言
- **io_uring** - Linux 异步 I/O 接口
- **Tokio** - 异步运行时
- **Serde** - 序列化/反序列化
- **Tracing** - 日志和监控

## 性能特性

- io_uring 支持的零拷贝 I/O
- 异步并发处理
- 无锁数据结构 (crossbeam, parking_lot)
- 低延迟请求路由
