#!/bin/bash
# Production startup script for KuCoin Trading Bot

set -e

echo "🚀 Starting KuCoin Trading Bot in Production Mode"
echo "================================================"

# Function to handle shutdown gracefully
cleanup() {
    echo "📦 Shutting down services..."
    kill $BACKEND_PID $FRONTEND_PID 2>/dev/null || true
    exit 0
}

trap cleanup SIGTERM SIGINT

# Check required environment variables
if [ -z "$KUCOIN_API_KEY" ] || [ -z "$KUCOIN_API_SECRET" ] || [ -z "$KUCOIN_API_PASSPHRASE" ]; then
    echo "❌ Error: KuCoin API credentials not set"
    echo "Please set KUCOIN_API_KEY, KUCOIN_API_SECRET, and KUCOIN_API_PASSPHRASE"
    exit 1
fi

# Check database URL if using PostgreSQL
if [ "$DATABASE_TYPE" = "postgresql" ] && [ -z "$DATABASE_URL" ]; then
    echo "❌ Error: DATABASE_URL not set for PostgreSQL"
    exit 1
fi

# Start backend service
echo "🔧 Starting backend service..."
./bot &
BACKEND_PID=$!
echo "✅ Backend started with PID $BACKEND_PID"

# Wait for backend to be ready
echo "⏳ Waiting for backend to be ready..."
for i in {1..30}; do
    if curl -f http://localhost:8080/api/health >/dev/null 2>&1; then
        echo "✅ Backend is ready"
        break
    fi
    sleep 2
done

# Start frontend service
echo "🎨 Starting frontend service..."
cd frontend
npm start &
FRONTEND_PID=$!
echo "✅ Frontend started with PID $FRONTEND_PID"

# Wait for frontend to be ready
echo "⏳ Waiting for frontend to be ready..."
for i in {1..30}; do
    if curl -f http://localhost:3000 >/dev/null 2>&1; then
        echo "✅ Frontend is ready"
        break
    fi
    sleep 2
done

echo "================================================"
echo "✅ All services are running"
echo "Backend: http://localhost:8080"
echo "Frontend: http://localhost:3000"
echo "================================================"

# Keep the script running
wait $BACKEND_PID $FRONTEND_PID
