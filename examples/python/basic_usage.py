#!/usr/bin/env python3
"""
Basic usage examples for sandbox-rs Python bindings.

This script demonstrates the core functionality of the sandbox-rs library
through Python, showcasing different sandbox modes and operations.
"""

import asyncio
import sys
from pathlib import Path

# Add the project root to the path so we can import sandbox_rs
sys.path.insert(0, str(Path(__file__).parent.parent.parent / "python"))

import sandbox_rs
from sandbox_rs.asyncio_helpers import AsyncSandbox, quick_run, quick_run_lines


async def example_basic_operations():
    """Demonstrate basic sandbox operations."""
    print("=== Basic Sandbox Operations ===\n")
    
    # Example 1: Read-only sandbox
    print("1. Read-only sandbox:")
    sandbox = AsyncSandbox.read_only()
    result = await sandbox.run(["ls", "-la"])
    print(f"Exit code: {result['status']}")
    print(f"Output preview: {result['stdout'][:200]}...")
    
    # Example 2: Workspace-write sandbox
    print("\n2. Workspace-write sandbox:")
    sandbox = AsyncSandbox.workspace_write()
    result = await sandbox.run("echo 'Hello from Python sandbox!' > test_python.txt && cat test_python.txt")
    print(f"Exit code: {result['status']}")
    print(f"Output: {result['stdout'].decode()}")
    
    # Example 3: Policy inspection
    print("\n3. Policy inspection:")
    policy = sandbox.sandbox.policy()
    print(f"Policy: {policy}")
    print(f"Has full disk read access: {policy.has_full_disk_read_access()}")
    print(f"Has full disk write access: {policy.has_full_disk_write_access()}")
    print(f"Has full network access: {policy.has_full_network_access()}")


async def example_streaming_output():
    """Demonstrate streaming output processing."""
    print("\n=== Streaming Output ===\n")
    
    sandbox = AsyncSandbox.read_only()
    stdout_lines, stderr_lines = await sandbox.run_lines(["echo", "-e", "line1\\nline2\\nline3"])
    
    print("Stdout lines:")
    for i, line in enumerate(stdout_lines, 1):
        print(f"  {i}: {line}")
    
    if stderr_lines:
        print("Stderr lines:")
        for i, line in enumerate(stderr_lines, 1):
            print(f"  {i}: {line}")


async def example_custom_sandbox():
    """Demonstrate custom sandbox configuration."""
    print("\n=== Custom Sandbox Configuration ===\n")
    
    # Create a custom sandbox with specific writable roots
    writable_roots = ["/tmp", str(Path.cwd())]
    sandbox = AsyncSandbox.workspace_write_with_roots(writable_roots, network_access=False)
    
    print(f"Current working directory: {sandbox.sandbox.cwd()}")
    
    # Test writing to allowed location
    result = await sandbox.run("echo 'Custom sandbox test' > /tmp/sandbox_test.txt && cat /tmp/sandbox_test.txt")
    print(f"Write to /tmp result: {result['status']}")
    if result['status'] == 0:
        print(f"Output: {result['stdout'].decode().strip()}")
    
    # Clean up
    await sandbox.run("rm -f /tmp/sandbox_test.txt")


async def example_policy_changes():
    """Demonstrate runtime policy changes."""
    print("\n=== Runtime Policy Changes ===\n")
    
    # Start with read-only
    sandbox_obj = sandbox_rs.Sandbox.builder().read_only().build()
    print(f"Initial policy: {sandbox_obj.policy()}")
    
    # Try to write (should fail)
    process = await sandbox_obj.execute_shell("echo 'test' > /tmp/should_fail.txt")
    result = await process.output()
    print(f"Write attempt in read-only mode - Exit code: {result['status']}")
    
    # Change to workspace-write
    new_policy = sandbox_rs.SandboxPolicy.workspace_write()
    sandbox_obj.set_policy(new_policy)
    print(f"New policy: {sandbox_obj.policy()}")
    
    # Try to write again (should succeed)
    process = await sandbox_obj.execute_shell("echo 'success!' > test_policy_change.txt && cat test_policy_change.txt")
    result = await process.output()
    print(f"Write attempt in workspace-write mode - Exit code: {result['status']}")
    if result['status'] == 0:
        print(f"Output: {result['stdout'].decode().strip()}")


async def example_quick_utilities():
    """Demonstrate quick utility functions."""
    print("\n=== Quick Utility Functions ===\n")
    
    # Quick run with different modes
    print("1. Quick run (read-only):")
    result = await quick_run(["echo", "Hello from quick_run!"], mode="read_only")
    print(f"Output: {result['stdout'].decode().strip()}")
    
    print("\n2. Quick run lines (workspace-write):")
    stdout_lines, stderr_lines = await quick_run_lines(
        "echo 'Line 1' && echo 'Line 2' && echo 'Line 3'", 
        mode="workspace_write"
    )
    for i, line in enumerate(stdout_lines, 1):
        print(f"  Line {i}: {line}")


async def example_error_handling():
    """Demonstrate error handling."""
    print("\n=== Error Handling ===\n")
    
    sandbox = AsyncSandbox.read_only()
    
    try:
        # Try to run a non-existent command
        result = await sandbox.run(["nonexistent_command_12345"])
        print(f"Unexpected success: {result}")
    except Exception as e:
        print(f"Expected error for non-existent command: {e}")
    
    try:
        # Try to run an empty command
        result = await sandbox.run([])
        print(f"Unexpected success: {result}")
    except Exception as e:
        print(f"Expected error for empty command: {e}")


async def main():
    """Run all examples."""
    print("sandbox-rs Python Bindings - Basic Usage Examples")
    print("=" * 50)
    
    try:
        await example_basic_operations()
        await example_streaming_output()
        await example_custom_sandbox()
        await example_policy_changes()
        await example_quick_utilities()
        await example_error_handling()
        
        print("\n" + "=" * 50)
        print("All examples completed successfully!")
        
    except Exception as e:
        print(f"\nError running examples: {e}")
        import traceback
        traceback.print_exc()
        return 1
    
    return 0


if __name__ == "__main__":
    exit_code = asyncio.run(main())
    sys.exit(exit_code)
