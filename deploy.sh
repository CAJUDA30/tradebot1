#!/bin/bash

# Your AWS server details
AWS_IP="13.61.166.212"
KEY_PATH="~/Downloads/key.pem"

echo "🚀 Deploying to AWS Trading Bot..."

# 1. Push to GitHub
git add .
git commit -m "Update: $(date '+%Y-%m-%d %H:%M')"
git push origin main

# 2. Deploy to AWS
ssh -i $KEY_PATH ubuntu@$AWS_IP <<'ENDSSH'
echo "📦 Pulling latest code..."
cd /opt/trading-bot
git pull origin main

echo "🔨 Building backend..."
cargo build --release
sudo systemctl restart trading-bot

echo "🎨 Building frontend..."
cd frontend
npm install
npm run build

echo "🔄 Restarting frontend..."
pkill -f next
npx next start -H 0.0.0.0 -p 3001 > /dev/null 2>&1 &

echo "✅ Deployment complete!"
ENDSSH

echo ""
echo "✅ Deployed successfully!"
echo "📊 View your bot: http://$AWS_IP:3001"
