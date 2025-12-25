#!/bin/bash
# Playwright Test Runner for swe-terminal
# This script helps setup and run the integration tests

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Get script directory
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"
cd "$SCRIPT_DIR"

# Function to print colored output
print_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if Node.js is installed
check_node() {
    if ! command -v node &> /dev/null; then
        print_error "Node.js is not installed. Please install Node.js 18+ first."
        exit 1
    fi

    NODE_VERSION=$(node -v | cut -d'v' -f2 | cut -d'.' -f1)
    if [ "$NODE_VERSION" -lt 18 ]; then
        print_error "Node.js version must be 18 or higher. Current: $(node -v)"
        exit 1
    fi

    print_info "Node.js version: $(node -v) ✓"
}

# Check if Rust is installed
check_rust() {
    if ! command -v cargo &> /dev/null; then
        print_error "Rust/Cargo is not installed. Please install Rust first."
        exit 1
    fi

    print_info "Rust version: $(rustc --version) ✓"
}

# Install Node dependencies
install_deps() {
    print_info "Installing Node.js dependencies..."
    if [ ! -d "node_modules" ]; then
        npm install
    else
        print_info "Dependencies already installed. Skipping..."
    fi
}

# Install Playwright browsers
install_browsers() {
    print_info "Installing Playwright browsers..."
    if [ ! -d "$HOME/.cache/ms-playwright" ]; then
        npx playwright install --with-deps
    else
        print_info "Playwright browsers already installed. Skipping..."
    fi
}

# Build test harness
build_harness() {
    print_info "Building test harness..."
    cargo build --manifest-path test-harness/Cargo.toml --release
    print_info "Test harness built successfully ✓"
}

# Setup everything
setup() {
    print_info "Setting up Playwright tests for swe-terminal..."
    echo ""

    check_node
    check_rust
    echo ""

    install_deps
    echo ""

    install_browsers
    echo ""

    build_harness
    echo ""

    print_info "Setup complete! Run './run-tests.sh test' to start testing."
}

# Run tests
run_tests() {
    print_info "Running Playwright tests..."
    npm test
}

# Run tests in UI mode
run_ui() {
    print_info "Running Playwright tests in UI mode..."
    npm run test:ui
}

# Run tests in debug mode
run_debug() {
    print_info "Running Playwright tests in debug mode..."
    npm run test:debug
}

# Run tests with browser visible
run_headed() {
    print_info "Running Playwright tests with browser visible..."
    npm run test:headed
}

# Show test report
show_report() {
    print_info "Opening test report..."
    npm run test:report
}

# Start test harness manually
start_harness() {
    print_info "Starting test harness on http://localhost:3000..."
    print_warn "Press Ctrl+C to stop"
    npm run start:harness
}

# Clean test artifacts
clean() {
    print_info "Cleaning test artifacts..."
    npm run clean
    rm -rf node_modules
    cargo clean --manifest-path test-harness/Cargo.toml
    print_info "Clean complete ✓"
}

# Show usage
usage() {
    cat << EOF
Playwright Test Runner for swe-terminal

Usage: $0 [command]

Commands:
    setup           Setup environment (install deps, build harness)
    test            Run all tests
    ui              Run tests in UI mode (interactive)
    debug           Run tests in debug mode
    headed          Run tests with browser visible
    report          Show test report
    harness         Start test harness manually
    clean           Clean all artifacts
    help            Show this help message

Examples:
    $0 setup        # First time setup
    $0 test         # Run all tests
    $0 ui           # Interactive test runner
    $0 debug        # Debug failing tests

Environment Variables:
    RUST_LOG        Set log level (debug, info, warn, error)
    CI              Set to 'true' for CI mode
EOF
}

# Main
case "${1:-help}" in
    setup)
        setup
        ;;
    test)
        run_tests
        ;;
    ui)
        run_ui
        ;;
    debug)
        run_debug
        ;;
    headed)
        run_headed
        ;;
    report)
        show_report
        ;;
    harness)
        start_harness
        ;;
    clean)
        clean
        ;;
    help|--help|-h)
        usage
        ;;
    *)
        print_error "Unknown command: $1"
        echo ""
        usage
        exit 1
        ;;
esac
