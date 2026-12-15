#!/bin/bash
# UDS Test Runner Script
# Runs all test suites with proper setup and reporting

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
PROJECT_ROOT="/uds"
RESULTS_DIR="/uds/results"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)
TEST_RESULTS_DIR="$RESULTS_DIR/test_run_$TIMESTAMP"

# Test results
TOTAL_TESTS=0
PASSED_TESTS=0
FAILED_TESTS=0

# Logging functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[PASS]${NC} $1"
    ((PASSED_TESTS++))
}

log_error() {
    echo -e "${RED}[FAIL]${NC} $1"
    ((FAILED_TESTS++))
}

log_warning() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

# Setup test environment
setup_test_env() {
    log_info "Setting up test environment..."
    
    # Create results directory
    mkdir -p "$TEST_RESULTS_DIR"
    
    # Initialize UDS if not already initialized
    if [ ! -d "$HOME/.uds" ]; then
        uds init --skip-git
    fi
    
    # Start UDS daemon for tests that need it
    uds daemon start &
    DAEMON_PID=$!
    
    # Wait for daemon to start
    sleep 5
    
    # Verify daemon is running
    if ! pgrep -f "uds-daemon" > /dev/null; then
        log_error "Failed to start UDS daemon"
        exit 1
    fi
    
    log_success "Test environment setup complete"
}

# Cleanup test environment
cleanup_test_env() {
    log_info "Cleaning up test environment..."
    
    # Stop daemon
    if [ ! -z "$DAEMON_PID" ]; then
        kill $DAEMON_PID 2>/dev/null || true
        wait $DAEMON_PID 2>/dev/null || true
    fi
    
    # Kill any remaining daemon processes
    pkill -f "uds-daemon" 2>/dev/null || true
    
    log_success "Test environment cleaned up"
}

# Run Rust unit tests
run_rust_tests() {
    log_info "Running Rust unit tests..."
    
    ((TOTAL_TESTS++))
    
    cd "$PROJECT_ROOT"
    
    if cargo test --lib --bins --all-features -- --test-threads=1 > "$TEST_RESULTS_DIR/rust_tests.log" 2>&1; then
        log_success "Rust unit tests"
    else
        log_error "Rust unit tests"
        tail -20 "$TEST_RESULTS_DIR/rust_tests.log"
    fi
}

# Run Rust integration tests
run_rust_integration_tests() {
    log_info "Running Rust integration tests..."
    
    ((TOTAL_TESTS++))
    
    cd "$PROJECT_ROOT"
    
    if cargo test --test '*' --all-features -- --test-threads=1 > "$TEST_RESULTS_DIR/rust_integration_tests.log" 2>&1; then
        log_success "Rust integration tests"
    else
        log_error "Rust integration tests"
        tail -20 "$TEST_RESULTS_DIR/rust_integration_tests.log"
    fi
}

# Run Web unit tests
run_web_tests() {
    log_info "Running Web unit tests..."
    
    ((TOTAL_TESTS++))
    
    cd "$PROJECT_ROOT/web"
    
    if npm test > "$TEST_RESULTS_DIR/web_tests.log" 2>&1; then
        log_success "Web unit tests"
    else
        log_error "Web unit tests"
        tail -20 "$TEST_RESULTS_DIR/web_tests.log"
    fi
}

# Run Web E2E tests
run_web_e2e_tests() {
    log_info "Running Web E2E tests..."
    
    ((TOTAL_TESTS++))
    
    cd "$PROJECT_ROOT/web"
    
    # Ensure web interface is built
    if [ ! -d "dist" ]; then
        npm run build
    fi
    
    if npm run test:e2e > "$TEST_RESULTS_DIR/web_e2e_tests.log" 2>&1; then
        log_success "Web E2E tests"
    else
        log_error "Web E2E tests"
        tail -20 "$TEST_RESULTS_DIR/web_e2e_tests.log"
    fi
}

# Run performance tests
run_performance_tests() {
    log_info "Running performance tests..."
    
    ((TOTAL_TESTS++))
    
    cd "$PROJECT_ROOT"
    
    # Run Rust benchmarks
    if cargo criterion --all-features > "$TEST_RESULTS_DIR/performance_tests.log" 2>&1; then
        log_success "Performance tests"
    else
        log_error "Performance tests"
        tail -20 "$TEST_RESULTS_DIR/performance_tests.log"
    fi
}

# Run security tests
run_security_tests() {
    log_info "Running security tests..."
    
    ((TOTAL_TESTS++))
    
    cd "$PROJECT_ROOT"
    
    # Run security audit
    if cargo audit > "$TEST_RESULTS_DIR/security_tests.log" 2>&1; then
        log_success "Security tests"
    else
        log_error "Security tests"
        tail -20 "$TEST_RESULTS_DIR/security_tests.log"
    fi
}

# Run Docker tests
run_docker_tests() {
    log_info "Running Docker tests..."
    
    ((TOTAL_TESTS++))
    
    cd "$PROJECT_ROOT"
    
    # Build test image
    if docker build -t uds:test -f tests/Dockerfile . > "$TEST_RESULTS_DIR/docker_build.log" 2>&1; then
        # Run container tests
        if docker run --rm uds:test bash -c "uds --version && uds init && uds snapshot create --message 'Docker test'" > "$TEST_RESULTS_DIR/docker_tests.log" 2>&1; then
            log_success "Docker tests"
        else
            log_error "Docker tests"
            tail -20 "$TEST_RESULTS_DIR/docker_tests.log"
        fi
    else
        log_error "Docker build failed"
        tail -20 "$TEST_RESULTS_DIR/docker_build.log"
    fi
}

# Generate test report
generate_test_report() {
    log_info "Generating test report..."
    
    local report_file="$TEST_RESULTS_DIR/test_report.html"
    
    cat > "$report_file" << EOF
<!DOCTYPE html>
<html>
<head>
    <title>UDS Test Report</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; }
        .header { background: #f0f0f0; padding: 20px; border-radius: 5px; margin-bottom: 20px; }
        .summary { margin: 20px 0; }
        .passed { color: green; font-weight: bold; }
        .failed { color: red; font-weight: bold; }
        .test-section { margin: 20px 0; padding: 15px; border: 1px solid #ddd; border-radius: 5px; }
        .log { background: #f5f5f5; padding: 10px; border-radius: 3px; font-family: monospace; white-space: pre-wrap; max-height: 200px; overflow-y: auto; }
        .timestamp { color: #666; font-size: 0.9em; }
    </style>
</head>
<body>
    <div class="header">
        <h1>UDS Test Report</h1>
        <p class="timestamp">Generated: $(date)</p>
        <p>Test Run: $TIMESTAMP</p>
    </div>
    
    <div class="summary">
        <h2>Summary</h2>
        <p>Total Test Suites: $TOTAL_TESTS</p>
        <p class="passed">Passed: $PASSED_TESTS</p>
        <p class="failed">Failed: $FAILED_TESTS</p>
        <p>Success Rate: $(( PASSED_TESTS * 100 / TOTAL_TESTS ))%</p>
    </div>
    
    <div class="test-section">
        <h2>Test Logs</h2>
EOF

    # Add log sections for each test
    for test_log in "$TEST_RESULTS_DIR"/*.log; do
        local test_name=$(basename "$test_log" .log)
        echo "<h3>$test_name</h3>" >> "$report_file"
        echo "<div class='log'>" >> "$report_file"
        head -50 "$test_log" >> "$report_file"
        echo "</div>" >> "$report_file"
    done
    
    cat >> "$report_file" << EOF
    </div>
</body>
</html>
EOF

    log_success "Test report generated: $report_file"
}

# Calculate coverage
calculate_coverage() {
    log_info "Calculating test coverage..."
    
    cd "$PROJECT_ROOT"
    
    # Rust coverage
    if command -v cargo-tarpaulin >/dev/null 2>&1; then
        cargo tarpaulin --out Xml --output-dir "$TEST_RESULTS_DIR" --skip-clean
    fi
    
    # Web coverage
    cd "$PROJECT_ROOT/web"
    if [ -f "package.json" ] && grep -q "test:coverage" package.json; then
        npm run test:coverage
    fi
    
    log_success "Coverage calculation completed"
}

# Main execution
main() {
    echo -e "${BLUE}"
    echo "╔══════════════════════════════════════════════════════════════╗"
    echo "║                    UDS Test Suite                           ║"
    echo "║              Comprehensive System Testing                  ║"
    echo "╚══════════════════════════════════════════════════════════════╝"
    echo -e "${NC}"
    
    # Setup
    setup_test_env
    
    # Run tests
    log_info "Starting test suite..."
    
    # Determine which tests to run based on arguments
    if [ $# -eq 0 ]; then
        # Run all tests
        run_rust_tests
        run_rust_integration_tests
        run_web_tests
        run_web_e2e_tests
        run_performance_tests
        run_security_tests
        run_docker_tests
    else
        # Run specific tests
        for test_type in "$@"; do
            case "$test_type" in
                "rust")
                    run_rust_tests
                    ;;
                "rust-integration")
                    run_rust_integration_tests
                    ;;
                "web")
                    run_web_tests
                    ;;
                "e2e")
                    run_web_e2e_tests
                    ;;
                "performance")
                    run_performance_tests
                    ;;
                "security")
                    run_security_tests
                    ;;
                "docker")
                    run_docker_tests
                    ;;
                *)
                    log_warning "Unknown test type: $test_type"
                    ;;
            esac
        done
    fi
    
    # Calculate coverage
    calculate_coverage
    
    # Cleanup
    cleanup_test_env
    
    # Generate report
    generate_test_report
    
    # Show summary
    echo -e "${BLUE}"
    echo "╔══════════════════════════════════════════════════════════════╗"
    echo "║                    Test Summary                           ║"
    echo "╚══════════════════════════════════════════════════════════════╝"
    echo -e "${NC}"
    
    echo -e "Total Test Suites: $TOTAL_TESTS"
    echo -e "${GREEN}Passed: $PASSED_TESTS${NC}"
    echo -e "${RED}Failed: $FAILED_TESTS${NC}"
    
    local success_rate=$(( PASSED_TESTS * 100 / TOTAL_TESTS ))
    echo -e "Success Rate: $success_rate%"
    
    if [ $FAILED_TESTS -eq 0 ]; then
        echo -e "${GREEN}🎉 All tests passed!${NC}"
        exit 0
    else
        echo -e "${RED}❌ Some tests failed. Check the report for details.${NC}"
        exit 1
    fi
}

# Handle script interruption
trap cleanup_test_env EXIT INT TERM

# Change to project root
cd "$PROJECT_ROOT"

# Run main function
main "$@"
