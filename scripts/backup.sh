#!/bin/bash
# backup.sh - Backup script for trading data and configuration

set -e

BACKUP_DIR="./backups/$(date +%Y%m%d_%H%M%S)"
mkdir -p "$BACKUP_DIR"

echo "💾 Creating backup in $BACKUP_DIR"

# Backup PostgreSQL database
echo "Backing up database..."
docker exec trading-db pg_dump -U trader trading > "$BACKUP_DIR/database.sql"

# Backup Redis data
echo "Backing up Redis..."
docker exec trading-cache redis-cli --no-auth-warning -a "$REDIS_PASSWORD" SAVE
docker cp trading-cache:/data/dump.rdb "$BACKUP_DIR/redis-dump.rdb"

# Backup logs
echo "Backing up logs..."
cp -r logs "$BACKUP_DIR/logs"

# Backup configuration
echo "Backing up configuration..."
cp -r config "$BACKUP_DIR/config"

echo "✅ Backup complete: $BACKUP_DIR"

