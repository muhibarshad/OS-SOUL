#!/bin/bash
# UDS CLI Wrapper Script

API_BASE="http://localhost:8888/api/v1"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

# Help function
show_help() {
    echo "UDS CLI - Universal Development Setup"
    echo ""
    echo "Usage: $0 [COMMAND] [OPTIONS]"
    echo ""
    echo "Commands:"
    echo "  status          Show system status"
    echo "  list            List all snapshots"
    echo "  create [desc]   Create new snapshot"
    echo "  get [id]        Get snapshot details"
    echo "  sync            Trigger sync"
    echo "  restore [id]    Restore from snapshot"
    echo "  health          Check API health"
    echo "  help            Show this help"
    echo ""
    echo "Examples:"
    echo "  $0 status"
    echo "  $0 create 'Daily backup'"
    echo "  $0 get snap_abc123"
    echo "  $0 restore snap_abc123"
}

# Check if API is available
check_api() {
    if ! curl -s "$API_BASE/../health" > /dev/null 2>&1; then
        print_error "UDS API is not running on $API_BASE"
        print_error "Start the daemon first: cd uds-daemon-standalone && cargo run"
        exit 1
    fi
}

# Status command
cmd_status() {
    print_status "Getting system status..."
    curl -s "$API_BASE/status" | jq '.'
}

# List snapshots
cmd_list() {
    print_status "Listing snapshots..."
    curl -s "$API_BASE/snapshots" | jq '.data[] | {id, description, created_at, tags}'
}

# Create snapshot
cmd_create() {
    local description="$1"
    if [ -z "$description" ]; then
        description="Snapshot created at $(date)"
    fi
    
    print_status "Creating snapshot: $description"
    curl -s -X POST "$API_BASE/snapshots" \
        -H "Content-Type: application/json" \
        -d "{
            \"description\": \"$description\",
            \"capture_packages\": true,
            \"capture_dotfiles\": true,
            \"capture_desktop\": false,
            \"capture_vault\": false,
            \"tags\": [\"cli\"],
            \"encrypt\": false
        }" | jq '.'
}

# Get snapshot details
cmd_get() {
    local snapshot_id="$1"
    if [ -z "$snapshot_id" ]; then
        print_error "Please provide a snapshot ID"
        exit 1
    fi
    
    print_status "Getting snapshot: $snapshot_id"
    curl -s "$API_BASE/snapshots/$snapshot_id" | jq '.'
}

# Sync command
cmd_sync() {
    print_status "Triggering sync..."
    curl -s -X POST "$API_BASE/sync/trigger" \
        -H "Content-Type: application/json" \
        -d '{}' | jq '.'
}

# Restore command
cmd_restore() {
    local snapshot_id="$1"
    if [ -z "$snapshot_id" ]; then
        print_error "Please provide a snapshot ID"
        exit 1
    fi
    
    print_warning "This will restore from snapshot: $snapshot_id"
    read -p "Are you sure? (y/N): " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        print_status "Restoring from snapshot: $snapshot_id"
        curl -s -X POST "$API_BASE/restore" \
            -H "Content-Type: application/json" \
            -d "{\"snapshot_id\": \"$snapshot_id\"}" | jq '.'
    else
        print_status "Restore cancelled"
    fi
}

# Health check
cmd_health() {
    print_status "Checking API health..."
    curl -s "$API_BASE/../health" | jq '.'
}

# Main script logic
case "$1" in
    status)
        check_api
        cmd_status
        ;;
    list)
        check_api
        cmd_list
        ;;
    create)
        check_api
        cmd_create "$2"
        ;;
    get)
        check_api
        cmd_get "$2"
        ;;
    sync)
        check_api
        cmd_sync
        ;;
    restore)
        check_api
        cmd_restore "$2"
        ;;
    health)
        cmd_health
        ;;
    help|--help|-h)
        show_help
        ;;
    *)
        echo "Unknown command: $1"
        echo ""
        show_help
        exit 1
        ;;
esac
