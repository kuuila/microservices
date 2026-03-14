#!/bin/bash
# Run all AI Agent Microservices

set -e

echo "🚀 Starting AI Agent Microservices..."

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

# Check if cargo is installed
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}Error: cargo is not installed${NC}"
    exit 1
fi

# Build
echo -e "${YELLOW}Building services...${NC}"
cargo build --release

# Start services in background
echo -e "${GREEN}Starting Gateway (port 8080)...${NC}"
cargo run --bin gateway &
GATEWAY_PID=$!

sleep 2

echo -e "${GREEN}Starting LLM Service (port 8081)...${NC}"
cargo run --bin llm-service &
LLM_PID=$!

sleep 1

echo -e "${GREEN}Starting Agent Service (port 8082)...${NC}"
cargo run --bin agent-service &
AGENT_PID=$!

sleep 1

echo -e "${GREEN}Starting Tool Service (port 8083)...${NC}"
cargo run --bin tool-service &
TOOL_PID=$!

sleep 1

echo -e "${GREEN}Starting Memory Service (port 8084)...${NC}"
cargo run --bin memory-service &
MEMORY_PID=$!

echo ""
echo -e "${GREEN}✅ All services started!${NC}"
echo ""
echo "Services:"
echo "  - Gateway:    http://localhost:8080"
echo "  - LLM:        http://localhost:8081"
echo "  - Agent:      http://localhost:8082"
echo "  - Tool:       http://localhost:8083"
echo "  - Memory:     http://localhost:8084"
echo ""
echo "Press Ctrl+C to stop all services"

# Wait for interrupt
trap "kill $GATEWAY_PID $LLM_PID $AGENT_PID $TOOL_PID $MEMORY_PID 2>/dev/null; exit" INT TERM

wait
