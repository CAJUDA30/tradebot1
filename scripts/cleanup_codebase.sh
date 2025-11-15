#!/bin/bash

# ============================================================================
# Codebase Cleanup Script - Removes Duplicate and Obsolete Files
# ============================================================================
# WARNING: This script will permanently delete files. Ensure you have a backup!
# ============================================================================

set -e  # Exit on any error

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${GREEN}✅ $1${NC}"
}

print_warning() {
    echo -e "${YELLOW}⚠️  $1${NC}"
}

print_error() {
    echo -e "${RED}❌ $1${NC}"
}

print_info() {
    echo -e "${BLUE}ℹ️  $1${NC}"
}

# Header
echo "═══════════════════════════════════════════════════════════════════════════════"
echo "                       CODEBASE CLEANUP UTILITY                                "
echo "═══════════════════════════════════════════════════════════════════════════════"
echo ""

# Check if we're in the project root
if [ ! -f "Cargo.toml" ]; then
    print_error "Must be run from project root directory"
    exit 1
fi

# Check git status
if [[ -n $(git status -s) ]]; then
    print_warning "Uncommitted changes detected!"
    echo "Please commit or stash your changes before running cleanup."
    read -p "Continue anyway? (y/N): " -n 1 -r
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        print_info "Cleanup cancelled"
        exit 0
    fi
fi

# Create backup branch
print_info "Creating backup branch..."
BACKUP_BRANCH="cleanup-backup-$(date +%Y%m%d-%H%M%S)"
git checkout -b "$BACKUP_BRANCH" 2>/dev/null || {
    print_warning "Could not create backup branch (may already exist)"
}

# Count files before cleanup
FILES_BEFORE=$(find . -type f \( -name "*.rs" -o -name "*.ts" -o -name "*.tsx" -o -name "*.md" \) | wc -l)

echo ""
echo "🔍 Files to be removed:"
echo "───────────────────────────────────────────────────────────────────────────────"

# Backend files to remove
BACKEND_FILES=(
    "src/exchange/kucoin.rs"
    "src/api/trading_api.rs"
    "src/strategies/manager.rs"
    "src/strategies/momentum.rs"
    "src/strategies/scalping.rs"
    "src/strategies/new_listing.rs"
)

# Frontend files to remove
FRONTEND_FILES=(
    "frontend/src/services/api.service.ts"
    "frontend/src/services/BulletproofWebSocketManager.ts"
)

# Documentation files to remove
DOC_FILES=(
    "INTEGRATION_PLAN.md"
    "INTEGRATION_COMPLETE.md"
    "INTEGRATION_STATUS_COMPLETE.md"
    "BACKEND_INTEGRATION_COMPLETE.md"
    "FORENSIC_FRONTEND_BACKEND_AUDIT.md"
    "IMPLEMENTATION_COMPLETE.md"
    "SESSION_COMPLETE_SUMMARY.md"
    "QUICKSTART.md"
    "BROWSER_CONSOLE_ERRORS_FIXED.md"
)

# Display files to be removed
echo "Backend files (${#BACKEND_FILES[@]}):"
for file in "${BACKEND_FILES[@]}"; do
    if [ -f "$file" ]; then
        echo "  - $file ($(wc -l < "$file") lines)"
    fi
done

echo ""
echo "Frontend files (${#FRONTEND_FILES[@]}):"
for file in "${FRONTEND_FILES[@]}"; do
    if [ -f "$file" ]; then
        echo "  - $file ($(wc -l < "$file") lines)"
    fi
done

echo ""
echo "Documentation files (${#DOC_FILES[@]}):"
for file in "${DOC_FILES[@]}"; do
    if [ -f "$file" ]; then
        echo "  - $file ($(wc -l < "$file") lines)"
    fi
done

echo ""
echo "───────────────────────────────────────────────────────────────────────────────"

# Confirm deletion
read -p "🗑️  Remove these files? (y/N): " -n 1 -r
echo
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    print_info "Cleanup cancelled"
    exit 0
fi

echo ""
echo "🧹 Starting cleanup..."
echo ""

# Remove backend files
for file in "${BACKEND_FILES[@]}"; do
    if [ -f "$file" ]; then
        rm -f "$file"
        print_status "Removed: $file"
    else
        print_warning "Not found: $file"
    fi
done

# Remove frontend files
for file in "${FRONTEND_FILES[@]}"; do
    if [ -f "$file" ]; then
        rm -f "$file"
        print_status "Removed: $file"
    else
        print_warning "Not found: $file"
    fi
done

# Remove documentation files
for file in "${DOC_FILES[@]}"; do
    if [ -f "$file" ]; then
        rm -f "$file"
        print_status "Removed: $file"
    else
        print_warning "Not found: $file"
    fi
done

echo ""
echo "📝 Updating import references..."
echo ""

# Update Rust imports if files exist
if [ -f "src/exchange/mod.rs" ]; then
    # Check if the file contains the old import
    if grep -q "pub use kucoin::KuCoinClient" src/exchange/mod.rs 2>/dev/null; then
        # Comment out old import instead of removing
        sed -i.bak 's/pub use kucoin::KuCoinClient/\/\/ pub use kucoin::KuCoinClient (removed - use kucoin_real)/' src/exchange/mod.rs
        rm -f src/exchange/mod.rs.bak
        print_status "Updated: src/exchange/mod.rs"
    fi
fi

if [ -f "src/api/mod.rs" ]; then
    # Check if the file contains the old import
    if grep -q "pub use trading_api" src/api/mod.rs 2>/dev/null; then
        # Comment out old import
        sed -i.bak 's/pub use trading_api/\/\/ pub use trading_api (removed - use trading_api_real)/' src/api/mod.rs
        rm -f src/api/mod.rs.bak
        print_status "Updated: src/api/mod.rs"
    fi
fi

# Clean up empty strategy module
if [ -f "src/strategies/mod.rs" ]; then
    echo "// Strategy module - AI consensus replaces traditional strategies" > src/strategies/mod.rs
    echo "// Legacy strategy implementations have been removed" >> src/strategies/mod.rs
    print_status "Updated: src/strategies/mod.rs"
fi

echo ""
echo "🧪 Running verification..."
echo ""

# Check Rust compilation
print_info "Checking Rust compilation..."
if cargo check --quiet 2>/dev/null; then
    print_status "Rust code compiles successfully"
else
    print_warning "Rust compilation has warnings/errors - manual fixes may be needed"
fi

# Check TypeScript compilation
print_info "Checking TypeScript compilation..."
cd frontend
if npm run build --silent > /dev/null 2>&1; then
    print_status "TypeScript code builds successfully"
else
    print_warning "TypeScript build has issues - manual fixes may be needed"
fi
cd ..

# Count files after cleanup
FILES_AFTER=$(find . -type f \( -name "*.rs" -o -name "*.ts" -o -name "*.tsx" -o -name "*.md" \) | wc -l)
FILES_REMOVED=$((FILES_BEFORE - FILES_AFTER))

echo ""
echo "═══════════════════════════════════════════════════════════════════════════════"
echo "                            CLEANUP COMPLETE                                   "
echo "═══════════════════════════════════════════════════════════════════════════════"
echo ""
print_status "Files removed: $FILES_REMOVED"
print_status "Files before: $FILES_BEFORE"
print_status "Files after: $FILES_AFTER"
echo ""
echo "📋 Next steps:"
echo "  1. Review changes: git status"
echo "  2. Test the application: cargo run & npm run dev"
echo "  3. Run full test suite: ./scripts/run_tests.sh"
echo "  4. Commit changes: git add -A && git commit -m \"chore: Remove obsolete and duplicate files\""
echo ""
print_info "Backup branch created: $BACKUP_BRANCH"
echo ""
echo "═══════════════════════════════════════════════════════════════════════════════"
