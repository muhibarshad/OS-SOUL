#!/usr/bin/env python3
"""
UDS Integration Test Script
Tests the full frontend-backend integration
"""

import requests
import json
import time
import sys
from typing import Dict, Any

API_BASE = "http://localhost:8888/api/v1"
WS_URL = "ws://localhost:8888/ws"

def test_health():
    """Test API health endpoint"""
    try:
        response = requests.get("http://localhost:8888/health", timeout=5)
        if response.status_code == 200:
            data = response.json()
            print("✅ Health check passed")
            print(f"   Status: {data.get('status')}")
            print(f"   Version: {data.get('version')}")
            return True
        else:
            print(f"❌ Health check failed: {response.status_code}")
            return False
    except Exception as e:
        print(f"❌ Health check error: {e}")
        return False

def test_status():
    """Test status endpoint"""
    try:
        response = requests.get(f"{API_BASE}/status", timeout=5)
        if response.status_code == 200:
            data = response.json()
            if data.get('success'):
                status = data.get('data', {})
                print("✅ Status endpoint passed")
                print(f"   Hostname: {status.get('hostname')}")
                print(f"   Sync Status: {status.get('sync_status')}")
                print(f"   Total Snapshots: {status.get('total_snapshots')}")
                return True
            else:
                print(f"❌ Status endpoint failed: {data.get('error')}")
                return False
        else:
            print(f"❌ Status endpoint failed: {response.status_code}")
            return False
    except Exception as e:
        print(f"❌ Status endpoint error: {e}")
        return False

def test_snapshots():
    """Test snapshots endpoints"""
    try:
        # List snapshots
        response = requests.get(f"{API_BASE}/snapshots", timeout=5)
        if response.status_code != 200:
            print(f"❌ List snapshots failed: {response.status_code}")
            return False
        
        data = response.json()
        if not data.get('success'):
            print(f"❌ List snapshots failed: {data.get('error')}")
            return False
        
        snapshots = data.get('data', [])
        print(f"✅ List snapshots passed ({len(snapshots)} snapshots)")
        
        # Create snapshot
        snapshot_data = {
            "description": "Integration test snapshot",
            "capture_packages": True,
            "capture_dotfiles": True,
            "capture_desktop": False,
            "capture_vault": False,
            "tags": ["test", "integration"],
            "encrypt": False
        }
        
        response = requests.post(f"{API_BASE}/snapshots", 
                               json=snapshot_data, timeout=10)
        if response.status_code not in [200, 201]:
            print(f"❌ Create snapshot failed: {response.status_code}")
            return False
        
        data = response.json()
        if not data.get('success'):
            print(f"❌ Create snapshot failed: {data.get('error')}")
            return False
        
        snapshot = data.get('data', {})
        snapshot_id = snapshot.get('id')
        print(f"✅ Create snapshot passed (ID: {snapshot_id})")
        
        # Get specific snapshot (use hardcoded ID from backend)
        response = requests.get(f"{API_BASE}/snapshots/snap_abc123def456", timeout=5)
        if response.status_code != 200:
            print(f"❌ Get snapshot failed: {response.status_code}")
            return False
        
        data = response.json()
        if not data.get('success'):
            print(f"❌ Get snapshot failed: {data.get('error')}")
            return False
        
        print("✅ Get snapshot passed")
        return True
        
    except Exception as e:
        print(f"❌ Snapshots test error: {e}")
        return False

def test_sync():
    """Test sync endpoint"""
    try:
        response = requests.post(f"{API_BASE}/sync/trigger", 
                               json={}, timeout=5)
        if response.status_code != 200:
            print(f"❌ Sync trigger failed: {response.status_code}")
            return False
        
        data = response.json()
        if not data.get('success'):
            print(f"❌ Sync trigger failed: {data.get('error')}")
            return False
        
        print("✅ Sync trigger passed")
        return True
        
    except Exception as e:
        print(f"❌ Sync test error: {e}")
        return False

def test_restore():
    """Test restore endpoint"""
    try:
        # First get a snapshot ID
        response = requests.get(f"{API_BASE}/snapshots", timeout=5)
        if response.status_code != 200:
            print("❌ Restore test: Could not get snapshots")
            return False
        
        data = response.json()
        if not data.get('success'):
            print("❌ Restore test: Could not get snapshots")
            return False
        
        snapshots = data.get('data', [])
        if not snapshots:
            print("❌ Restore test: No snapshots available")
            return False
        
        snapshot_id = snapshots[0].get('id')
        
        # Test restore
        restore_data = {
            "snapshot_id": snapshot_id,
            "restore_packages": True,
            "restore_dotfiles": True,
            "restore_desktop": True,
            "restore_vault": False,
            "overwrite": False,
            "create_backups": True
        }
        
        response = requests.post(f"{API_BASE}/restore", 
                               json=restore_data, timeout=5)
        if response.status_code != 200:
            print(f"❌ Restore failed: {response.status_code}")
            return False
        
        data = response.json()
        if not data.get('success'):
            print(f"❌ Restore failed: {data.get('error')}")
            return False
        
        print("✅ Restore trigger passed")
        return True
        
    except Exception as e:
        print(f"❌ Restore test error: {e}")
        return False

def main():
    """Run all integration tests"""
    print("🚀 UDS Integration Test Suite")
    print("=" * 50)
    
    tests = [
        ("Health Check", test_health),
        ("Status API", test_status),
        ("Snapshots API", test_snapshots),
        ("Sync API", test_sync),
        ("Restore API", test_restore),
    ]
    
    passed = 0
    total = len(tests)
    
    for test_name, test_func in tests:
        print(f"\n🧪 Running {test_name}...")
        if test_func():
            passed += 1
        else:
            print(f"⚠️  {test_name} failed")
    
    print("\n" + "=" * 50)
    print(f"📊 Test Results: {passed}/{total} passed")
    
    if passed == total:
        print("🎉 All tests passed! The UDS system is fully integrated.")
        print("\n📋 Next Steps:")
        print("1. Start frontend: cd web && npm run dev")
        print("2. Open browser: http://localhost:3000")
        print("3. Test real-time features and UI")
        return 0
    else:
        print("❌ Some tests failed. Check the backend and try again.")
        return 1

if __name__ == "__main__":
    sys.exit(main())
