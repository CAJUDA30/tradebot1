#!/bin/bash
# deploy.sh - Complete deployment script for Ultimate KuCoin Trading Bot

set -e

echo "🚀 Starting Ultimate KuCoin Trading Bot Deployment v2.0"
echo "=================================================="

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if .env file exists
if [ ! -f .env ]; then
    echo -e "${RED}❌ Error: .env file not found${NC}"
    echo "Please copy .env.example to .env and configure your API keys"
    exit 1
fi

# Load environment variables
source .env

echo -e "${GREEN}✓${NC} Environment variables loaded"

# Check required API keys
if [ -z "$KUCOIN_API_KEY" ] || [ "$KUCOIN_API_KEY" = "YOUR_API_KEY" ]; then
    echo -e "${RED}❌ Error: KUCOIN_API_KEY not configured${NC}"
    exit 1
fi

echo -e "${GREEN}✓${NC} KuCoin API keys configured"

# Build check
echo ""
echo "📦 Building Rust application..."
if cargo build --release; then
    echo -e "${GREEN}✓${NC} Rust build successful"
else
    echo -e "${RED}❌ Rust build failed${NC}"
    exit 1
fi

# Frontend build
echo ""
echo "🎨 Building frontend..."
cd frontend
if npm install && npm run build; then
    echo -e "${GREEN}✓${NC} Frontend build successful"
else
    echo -e "${RED}❌ Frontend build failed${NC}"
    exit 1
fi
cd ..

# Docker build
echo ""
echo "🐳 Building Docker images..."
if docker-compose build --parallel; then
    echo -e "${GREEN}✓${NC} Docker images built successfully"
else
    echo -e "${RED}❌ Docker build failed${NC}"
    exit 1
fi

# Stop existing containers
echo ""
echo "🛑 Stopping existing containers..."
docker-compose down

# Start all services
echo ""
echo "🚀 Starting all services..."
if docker-compose up -d; then
    echo -e "${GREEN}✓${NC} All services started"
else
    echo -e "${RED}❌ Failed to start services${NC}"
    exit 1
fi

# Wait for services to be ready
echo ""
echo "⏳ Waiting for services to be ready..."
sleep 10

# Health check
echo ""
echo "🏥 Running health checks..."

# Check if containers are running
CONTAINERS=("trading-bot-primary" "trading-bot-secondary" "trading-bot-tertiary" "trading-db" "trading-cache" "trading-bot-frontend")
ALL_HEALTHY=true

for container in "${CONTAINERS[@]}"; do
    if docker ps | grep -q $container; then
        echo -e "${GREEN}✓${NC} $container is running"
    else
        echo -e "${RED}✗${NC} $container is NOT running"
        ALL_HEALTHY=false
    fi
done

# Final status
echo ""
echo "=================================================="
if [ "$ALL_HEALTHY" = true ]; then
    echo -e "${GREEN}✨ Deployment completed successfully!${NC}"
    echo ""
    echo "Access points:"
    echo "  📊 Dashboard:   http://localhost:3000"
    echo "  📈 Grafana:     http://localhost:3001 (admin/\$GRAFANA_PASSWORD)"
    echo "  🔍 Prometheus:  http://localhost:9090"
    echo ""
    echo "View logs:"
    echo "  docker-compose logs -f"
    echo ""
    echo "Stop all services:"
    echo "  docker-compose down"
else
    echo -e "${RED}⚠️  Deployment completed with errors${NC}"
    echo "Check logs with: docker-compose logs"
    exit 1
fi

