# 🚀 Quick Start Guide

## Prerequisites

- **Docker** and **Docker Compose** installed
- **Rust** 1.75+ (for local development)
- **Node.js** 20+ (for frontend development)
- **KuCoin Futures Account** with API keys

## Step-by-Step Setup

### 1. Clone and Configure

```bash
# Clone the repository
git clone <repository-url>
cd tb1

# Copy environment configuration
cp .env.production .env

# Edit .env with your actual API keys
nano .env  # or use your preferred editor
```

### 2. Configure API Keys

**Required (Minimum to run):**
```bash
KUCOIN_API_KEY=your_actual_api_key
KUCOIN_API_SECRET=your_actual_api_secret
KUCOIN_API_PASSPHRASE=your_actual_passphrase
```

**Optional (For 8-layer mode with sentiment):**
```bash
TWITTER_BEARER_TOKEN=your_twitter_token
GROK_API_KEY=your_grok_api_key
TELEGRAM_BOT_TOKEN=your_telegram_token
```

### 3. Deploy with Docker (Recommended)

```bash
# Make deployment script executable
chmod +x scripts/deploy.sh

# Run deployment
./scripts/deploy.sh
```

This will:
- Build Rust backend
- Build React frontend  
- Create Docker images
- Start all services (3 trading engines + frontend + database + monitoring)
- Run health checks

### 4. Access the Dashboard

Once deployed, access:

- **Trading Dashboard**: http://localhost:3000
- **Grafana Monitoring**: http://localhost:3001 (admin/your_password)
- **Prometheus Metrics**: http://localhost:9090

### 5. Monitor Operations

```bash
# View real-time logs
docker-compose logs -f

# View specific service logs
docker-compose logs -f trading-bot-primary

# Check system health
./scripts/health_check.sh

# View resource usage
docker stats
```

## Manual Build (Development)

### Backend

```bash
# Install dependencies and build
cargo build --release

# Run in sandbox mode
cargo run

# Run tests
cargo test
```

### Frontend

```bash
cd frontend

# Install dependencies
npm install

# Run development server
npm run dev

# Build for production
npm run build
```

## Configuration Modes

### Sandbox Mode (Default - Safe for Testing)
```bash
KUCOIN_SANDBOX=true
PRODUCTION=false
```
- Uses KuCoin sandbox environment
- No real money at risk
- Test all features safely

### Production Mode (Real Trading)
```bash
KUCOIN_SANDBOX=false
PRODUCTION=true
```
- ⚠️ **WARNING**: Uses real money
- Ensure thorough testing in sandbox first
- Monitor closely after deployment

## Safety Features

1. **Triple Redundancy**: 3 independent trading engines with automatic failover
2. **Risk Management**: Maximum 2% loss per trade, $500 daily loss limit
3. **Emergency Stop**: Can be triggered manually or automatically
4. **Consensus Requirement**: 85% agreement across 8 layers before trading

## Troubleshooting

### Bot not starting?
```bash
# Check logs for errors
docker-compose logs

# Verify API keys are correct
docker exec trading-bot-primary env | grep KUCOIN

# Restart services
docker-compose restart
```

### No trades executing?
- Verify consensus threshold is met (85%)
- Check sentiment analysis is enabled and working
- Review logs for blocked trades
- Ensure market conditions meet criteria

### Database connection issues?
```bash
# Check database status
docker exec trading-db psql -U trader -d trading -c "SELECT 1"

# Restart database
docker-compose restart postgres
```

## Stopping the Bot

```bash
# Graceful shutdown (recommended)
docker-compose down

# Emergency stop (immediate)
docker-compose kill
```

## Backup and Recovery

```bash
# Create backup
./scripts/backup.sh

# Backups are stored in ./backups/ directory
```

## Next Steps

1. ✅ Verify bot is running: http://localhost:3000
2. ✅ Check all 3 engines are healthy
3. ✅ Monitor first few trades in sandbox
4. ✅ Review sentiment analysis accuracy
5. ✅ Test emergency stop procedures
6. ✅ Set up alert webhooks
7. ✅ Configure Grafana dashboards

## Support

- **Documentation**: See [README.md](README.md)
- **Issues**: GitHub Issues
- **Logs**: `./logs/` directory or `docker-compose logs`

## Safety Reminder

⚠️ **Always start in SANDBOX mode and thoroughly test before using real funds!**

This bot trades automatically based on AI predictions. While it has safety measures, all trading involves risk. Never invest more than you can afford to lose.

