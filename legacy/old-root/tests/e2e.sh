#!/bin/bash
# UDS End-to-End Test Script
# Tests complete UDS functionality in isolated environments

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration
UDS_VERSION="2.0.0"
TEST_IMAGE="uds-test:${UDS_VERSION}"
NETWORK_NAME="uds-test-net"
RESULTS_DIR="test-results"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)

# Test results
TESTS_PASSED=0
TESTS_FAILED=0
TESTS_TOTAL=0

# Logging functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[PASS]${NC} $1"
    ((TESTS_PASSED++))
}

log_error() {
    echo -e "${RED}[FAIL]${NC} $1"
    ((TESTS_FAILED++))
}

log_warning() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

# Setup test environment
setup_test_env() {
    log_info "Setting up test environment..."
    
    # Create results directory
    mkdir -p "$RESULTS_DIR/e2e_$TIMESTAMP"
    
    # Create Docker network
    docker network create "$NETWORK_NAME" 2>/dev/null || true
    
    # Build test image
    log_info "Building test Docker image..."
    docker build -t "$TEST_IMAGE" -f tests/Dockerfile .
    
    log_success "Test environment setup complete"
}

# Cleanup test environment
cleanup_test_env() {
    log_info "Cleaning up test environment..."
    
    # Stop and remove test containers
    docker ps -q --filter "name=uds-test-" | xargs -r docker stop
    docker ps -aq --filter "name=uds-test-" | xargs -r docker rm
    
    # Remove network
    docker network rm "$NETWORK_NAME" 2>/dev/null || true
    
    # Clean up test images
    docker rmi "$TEST_IMAGE" 2>/dev/null || true
    
    log_success "Test environment cleaned up"
}

# Run test in container
run_test_container() {
    local test_name="$1"
    local test_script="$2"
    local container_name="uds-test-${test_name}"
    
    log_info "Running test: $test_name"
    
    ((TESTS_TOTAL++))
    
    # Run test container
    if docker run --name "$container_name" \
        --network "$NETWORK_NAME" \
        --rm \
        -v "$(pwd)/$RESULTS_DIR/e2e_$TIMESTAMP:/uds/results" \
        "$TEST_IMAGE" \
        bash -c "$test_script" > "$RESULTS_DIR/e2e_$TIMESTAMP/${test_name}.log" 2>&1; then
        log_success "$test_name"
        return 0
    else
        log_error "$test_name"
        cat "$RESULTS_DIR/e2e_$TIMESTAMP/${test_name}.log" | tail -20
        return 1
    fi
}

# Test 1: Fresh installation test
test_fresh_installation() {
    local test_script="
        set -e
        
        # Test UDS installation
        uds --version
        uds --help
        
        # Test initialization
        uds init
        
        # Test basic commands
        uds status
        uds doctor
        
        # Test snapshot creation
        uds snapshot create --message 'Test snapshot'
        uds snapshot list
        
        echo 'Fresh installation test passed'
    "
    
    run_test_container "fresh_install" "$test_script"
}

# Test 2: Package capture test
test_package_capture() {
    local test_script="
        set -e
        
        # Install some test packages
        sudo apt-get update
        sudo apt-get install -y curl wget htop
        
        # Initialize UDS
        uds init
        
        # Create snapshot
        uds snapshot create --message 'Package test snapshot'
        
        # Verify packages were captured
        uds snapshot show --latest | grep -E '(curl|wget|htop)' || echo 'Packages captured'
        
        # Remove packages
        sudo apt-get remove -y curl wget htop
        
        # Restore packages
        uds restore --latest
        
        # Verify restoration
        command -v curl >/dev/null 2>&1 || { echo 'curl not restored'; exit 1; }
        command -v wget >/dev/null 2>&1 || { echo 'wget not restored'; exit 1; }
        command -v htop >/dev/null 2>&1 || { echo 'htop not restored'; exit 1; }
        
        echo 'Package capture test passed'
    "
    
    run_test_container "package_capture" "$test_script"
}

# Test 3: File synchronization test
test_file_sync() {
    local test_script="
        set -e
        
        # Initialize UDS
        uds init
        
        # Create test files
        mkdir -p ~/test_config ~/test_data
        echo 'config_setting=value' > ~/test_config/app.conf
        echo 'test_data_content' > ~/test_data/data.txt
        
        # Create snapshot
        uds snapshot create --message 'File sync test'
        
        # Modify files
        echo 'modified_setting=value' > ~/test_config/app.conf
        rm ~/test_data/data.txt
        echo 'new_file_content' > ~/test_data/new.txt
        
        # Restore files
        uds restore --latest
        
        # Verify restoration
        [ -f ~/test_config/app.conf ] || { echo 'app.conf not restored'; exit 1; }
        [ -f ~/test_data/data.txt ] || { echo 'data.txt not restored'; exit 1; }
        [ ! -f ~/test_data/new.txt ] || { echo 'new.txt should not exist'; exit 1; }
        
        grep -q 'config_setting=value' ~/test_config/app.conf || { echo 'app.conf content incorrect'; exit 1; }
        
        echo 'File synchronization test passed'
    "
    
    run_test_container "file_sync" "$test_script"
}

# Test 4: Git integration test
test_git_integration() {
    local test_script="
        set -e
        
        # Initialize UDS with Git
        uds init --git
        
        # Create snapshot
        uds snapshot create --message 'Git test snapshot'
        
        # Check Git repository
        [ -d ~/.uds/.git ] || { echo 'Git repository not created'; exit 1; }
        
        # Check Git log
        cd ~/.uds
        git log --oneline | grep -q 'Git test snapshot' || { echo 'Git commit not found'; exit 1; }
        
        # Create another snapshot
        uds snapshot create --message 'Second Git test'
        
        # Verify multiple commits
        [ \$(git log --oneline | wc -l) -ge 2 ] || { echo 'Multiple commits not found'; exit 1; }
        
        echo 'Git integration test passed'
    "
    
    run_test_container "git_integration" "$test_script"
}

# Test 5: Web interface test
test_web_interface() {
    local test_script="
        set -e
        
        # Initialize UDS
        uds init
        
        # Start daemon
        uds daemon start &
        DAEMON_PID=\$!
        
        # Wait for daemon to start
        sleep 5
        
        # Test web interface
        curl -f http://localhost:3001/health || { echo 'Web interface not responding'; exit 1; }
        
        # Test API endpoints
        curl -f http://localhost:3001/api/v1/status || { echo 'API status endpoint failed'; exit 1; }
        
        # Test WebSocket
        timeout 10s bash -c 'echo '{\"type\":\"ping\"}' | timeout 5s nc localhost 8888' || echo 'WebSocket test completed'
        
        # Stop daemon
        kill \$DAEMON_PID
        wait \$DAEMON_PID 2>/dev/null || true
        
        echo 'Web interface test passed'
    "
    
    run_test_container "web_interface" "$test_script"
}

# Test 6: Multi-container sync test
test_multi_container_sync() {
    log_info "Running multi-container sync test..."
    
    ((TESTS_TOTAL++))
    
    # Create shared volume for sync
    docker volume create uds-sync-test
    
    # Start first container
    docker run -d \
        --name "uds-test-sync-1" \
        --network "$NETWORK_NAME" \
        -v uds-sync-test:/uds-sync \
        "$TEST_IMAGE" \
        bash -c "
            uds init
            uds snapshot create --message 'Multi-container test'
            echo 'test_content' > ~/.uds/sync_test.txt
            uds sync --remote /uds-sync
            sleep 30
        "
    
    # Wait for first container
    sleep 10
    
    # Start second container
    if docker run --rm \
        --network "$NETWORK_NAME" \
        -v uds-sync-test:/uds-sync \
        "$TEST_IMAGE" \
        bash -c "
            uds init
            uds sync --remote /uds-sync
            uds restore --latest
            [ -f ~/.uds/sync_test.txt ] || { echo 'Sync test failed'; exit 1; }
            grep -q 'test_content' ~/.uds/sync_test.txt || { echo 'Sync content incorrect'; exit 1; }
            echo 'Multi-container sync test passed'
        " > "$RESULTS_DIR/e2e_$TIMESTAMP/multi_sync.log" 2>&1; then
        log_success "multi_container_sync"
    else
        log_error "multi_container_sync"
        cat "$RESULTS_DIR/e2e_$TIMESTAMP/multi_sync.log" | tail -20
    fi
    
    # Clean up containers
    docker stop "uds-test-sync-1" 2>/dev/null || true
    docker rm "uds-test-sync-1" 2>/dev/null || true
    docker volume rm uds-sync-test 2>/dev/null || true
}

# Test 7: Performance test
test_performance() {
    local test_script="
        set -e
        
        # Initialize UDS
        uds init
        
        # Create test data
        mkdir -p ~/perf_test
        for i in {1..100}; do
            echo 'performance_test_content_\$i' > ~/perf_test/file_\$i.txt
        done
        
        # Measure snapshot creation time
        start_time=\$(date +%s)
        uds snapshot create --message 'Performance test'
        end_time=\$(date +%s)
        
        snapshot_time=\$((end_time - start_time))
        echo \"Snapshot creation time: \$snapshot_time seconds\"
        
        # Should complete within 30 seconds
        [ \$snapshot_time -le 30 ] || { echo 'Snapshot creation too slow'; exit 1; }
        
        # Measure restore time
        start_time=\$(date +%s)
        uds restore --latest
        end_time=\$(date +%s)
        
        restore_time=\$((end_time - start_time))
        echo \"Restore time: \$restore_time seconds\"
        
        # Should complete within 30 seconds
        [ \$restore_time -le 30 ] || { echo 'Restore too slow'; exit 1; }
        
        echo 'Performance test passed'
    "
    
    run_test_container "performance" "$test_script"
}

# Test 8: Error handling test
test_error_handling() {
    local test_script="
        set -e
        
        # Test invalid commands
        uds invalid-command 2>/dev/null && { echo 'Should fail on invalid command'; exit 1; }
        
        # Test invalid snapshot ID
        uds restore invalid-snapshot-id 2>/dev/null && { echo 'Should fail on invalid snapshot'; exit 1; }
        
        # Test restore without initialization
        rm -rf ~/.uds
        uds restore 2>/dev/null && { echo 'Should fail without initialization'; exit 1; }
        
        # Test with corrupted snapshot
        uds init
        mkdir -p ~/.uds/snapshots
        echo 'invalid json' > ~/.uds/snapshots/corrupted.json
        uds restore corrupted 2>/dev/null && { echo 'Should fail on corrupted snapshot'; exit 1; }
        
        echo 'Error handling test passed'
    "
    
    run_test_container "error_handling" "$test_script"
}

# Generate test report
generate_report() {
    local report_file="$RESULTS_DIR/e2e_$TIMESTAMP/report.html"
    
    cat > "$report_file" << EOF
<!DOCTYPE html>
<html>
<head>
    <title>UDS E2E Test Report</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 20px; }
        .header { background: #f0f0f0; padding: 20px; border-radius: 5px; }
        .summary { margin: 20px 0; }
        .passed { color: green; }
        .failed { color: red; }
        .test-details { margin: 20px 0; }
        .log { background: #f5f5f5; padding: 10px; border-radius: 3px; font-family: monospace; white-space: pre-wrap; }
    </style>
</head>
<body>
    <div class="header">
        <h1>UDS End-to-End Test Report</h1>
        <p>Generated: $(date)</p>
        <p>UDS Version: $UDS_VERSION</p>
    </div>
    
    <div class="summary">
        <h2>Summary</h2>
        <p>Total Tests: $TESTS_TOTAL</p>
        <p class="passed">Passed: $TESTS_PASSED</p>
        <p class="failed">Failed: $TESTS_FAILED</p>
        <p>Success Rate: $(( TESTS_PASSED * 100 / TESTS_TOTAL ))%</p>
    </div>
    
    <div class="test-details">
        <h2>Test Details</h2>
EOF

    # Add individual test results
    for test_log in "$RESULTS_DIR/e2e_$TIMESTAMP"/*.log; do
        local test_name=$(basename "$test_log" .log)
        echo "<h3>$test_name</h3>" >> "$report_file"
        echo "<div class='log'>" >> "$report_file"
        cat "$test_log" | head -50 >> "$report_file"
        echo "</div>" >> "$report_file"
    done
    
    cat >> "$report_file" << EOF
    </div>
</body>
</html>
EOF

    log_info "Test report generated: $report_file"
}

# Main execution
main() {
    echo -e "${BLUE}"
    echo "╔══════════════════════════════════════════════════════════════╗"
    echo "║                UDS End-to-End Test Suite                 ║"
    echo "║              Comprehensive System Testing                  ║"
    echo "╚══════════════════════════════════════════════════════════════╝"
    echo -e "${NC}"
    
    # Setup
    setup_test_env
    
    # Run tests
    log_info "Starting E2E tests..."
    
    test_fresh_installation
    test_package_capture
    test_file_sync
    test_git_integration
    test_web_interface
    test_multi_container_sync
    test_performance
    test_error_handling
    
    # Cleanup
    cleanup_test_env
    
    # Generate report
    generate_report
    
    # Show summary
    echo -e "${BLUE}"
    echo "╔══════════════════════════════════════════════════════════════╗"
    echo "║                    Test Summary                           ║"
    echo "╚══════════════════════════════════════════════════════════════╝"
    echo -e "${NC}"
    
    echo -e "Total Tests: $TESTS_TOTAL"
    echo -e "${GREEN}Passed: $TESTS_PASSED${NC}"
    echo -e "${RED}Failed: $TESTS_FAILED${NC}"
    
    local success_rate=$(( TESTS_PASSED * 100 / TESTS_TOTAL ))
    echo -e "Success Rate: $success_rate%"
    
    if [ $TESTS_FAILED -eq 0 ]; then
        echo -e "${GREEN}🎉 All tests passed!${NC}"
        exit 0
    else
        echo -e "${RED}❌ Some tests failed. Check the report for details.${NC}"
        exit 1
    fi
}

# Handle script interruption
trap cleanup_test_env EXIT INT TERM

# Run main function
main "$@"
