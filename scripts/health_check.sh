#!/bin/bash
# health_check.sh - System health check script

set -e

echo "🏥 Running system health checks..."

# Check Docker containers
echo ""
echo "Checking Docker containers:"
docker-compose ps

# Check logs for errors
echo ""
echo "Checking for recent errors:"
docker-compose logs --tail=50 | grep -i error || echo "No errors found"

# Check resource usage
echo ""
echo "Resource usage:"
docker stats --no-stream

echo ""
echo "✅ Health check complete"

