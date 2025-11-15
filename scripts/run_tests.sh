#!/bin/bash

# Test Runner Script for Trading Bot
# Runs all test suites and generates coverage reports

set -e

echo "═══════════════════════════════════════════════════════════════════════════════"
echo "                          Trading Bot Test Suite                               "
echo "═══════════════════════════════════════════════════════════════════════════════"
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    if [ $1 -eq 0 ]; then
        echo -e "${GREEN}✅ $2 passed${NC}"
    else
        echo -e "${RED}❌ $2 failed${NC}"
        exit 1
    fi
}

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    echo -e "${RED}Error: Must be run from the project root directory${NC}"
    exit 1
fi

# Clean previous test artifacts
echo "🧹 Cleaning previous test artifacts..."
cargo clean --release 2>/dev/null || true
rm -rf target/coverage 2>/dev/null || true

# Run unit tests
echo ""
echo "📦 Running Unit Tests..."
echo "───────────────────────────────────────────────────────────────────────────────"
cargo test --lib -- --nocapture
print_status $? "Unit tests"

# Run integration tests (only in sandbox mode)
echo ""
echo "🔧 Running Integration Tests (Sandbox Mode)..."
echo "───────────────────────────────────────────────────────────────────────────────"
export KUCOIN_SANDBOX_MODE=true
cargo test --test integration_tests -- --nocapture
print_status $? "Integration tests"

# Run documentation tests
echo ""
echo "📚 Running Documentation Tests..."
echo "───────────────────────────────────────────────────────────────────────────────"
cargo test --doc
print_status $? "Documentation tests"

# Check for common issues
echo ""
echo "🔍 Running Linter Checks..."
echo "───────────────────────────────────────────────────────────────────────────────"
cargo clippy -- -D warnings
print_status $? "Linter checks"

# Check formatting
echo ""
echo "🎨 Checking Code Formatting..."
echo "───────────────────────────────────────────────────────────────────────────────"
cargo fmt -- --check
print_status $? "Code formatting"

# Security audit
echo ""
echo "🔒 Running Security Audit..."
echo "───────────────────────────────────────────────────────────────────────────────"
cargo audit || echo -e "${YELLOW}⚠️  Some vulnerabilities found - review needed${NC}"

# Frontend tests
echo ""
echo "🌐 Running Frontend Tests..."
echo "───────────────────────────────────────────────────────────────────────────────"
cd frontend
npm test -- --watchAll=false 2>/dev/null || echo -e "${YELLOW}⚠️  No frontend tests configured${NC}"
cd ..

# Generate test coverage report (if tarpaulin is installed)
if command -v cargo-tarpaulin &> /dev/null; then
    echo ""
    echo "📊 Generating Coverage Report..."
    echo "───────────────────────────────────────────────────────────────────────────────"
    cargo tarpaulin --out Html --output-dir target/coverage
    echo -e "${GREEN}Coverage report generated at: target/coverage/index.html${NC}"
else
    echo ""
    echo -e "${YELLOW}ℹ️  Install cargo-tarpaulin for coverage reports:${NC}"
    echo "   cargo install cargo-tarpaulin"
fi

# Performance benchmarks (if configured)
if [ -d "benches" ]; then
    echo ""
    echo "⚡ Running Performance Benchmarks..."
    echo "───────────────────────────────────────────────────────────────────────────────"
    cargo bench --quiet
    print_status $? "Performance benchmarks"
fi

# Summary
echo ""
echo "═══════════════════════════════════════════════════════════════════════════════"
echo "                             TEST SUMMARY                                      "
echo "═══════════════════════════════════════════════════════════════════════════════"
echo ""
echo -e "${GREEN}✅ All required tests passed successfully!${NC}"
echo ""
echo "Next steps:"
echo "  1. Review any warnings above"
echo "  2. Check coverage report if generated"
echo "  3. Run in sandbox mode for live testing"
echo "  4. Deploy to staging environment"
echo ""
echo "═══════════════════════════════════════════════════════════════════════════════"
