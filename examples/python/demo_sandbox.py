#!/usr/bin/env python3
"""
Demonstration of sandbox-rs Python bindings.

This script showcases the key features of the sandbox-rs library
from Python, including different sandbox modes and process handling.
"""

import sys

try:
    import sandbox_rs
except ImportError:
    print("Please install sandbox-rs first with: maturin develop --features python")
    sys.exit(1)


def demo_basic_usage():
    """Demonstrate basic sandbox usage."""
    print("=== Basic Sandbox Usage ===\n")
    
    # Create a read-only sandbox
    print("1. Creating read-only sandbox...")
    sandbox = sandbox_rs.Sandbox.builder().read_only().build()
    print(f"   Policy: {sandbox.policy()}")
    print(f"   Working directory: {sandbox.cwd()}")
    
    # Execute a simple command
    print("\n2. Executing 'ls -la'...")
    process = sandbox.execute(["ls", "-la"])
    output = process.output()
    print(f"   Exit code: {output.status}")
    print(f"   Output length: {len(output.stdout)} bytes")
    
    # Execute a shell command
    print("\n3. Executing shell command...")
    process = sandbox.execute_shell("echo 'Hello from sandbox!' && date")
    output = process.output()
    print(f"   Exit code: {output.status}")
    print(f"   Has output: {len(output.stdout) > 0}")


def demo_sandbox_modes():
    """Demonstrate different sandbox modes."""
    print("\n=== Sandbox Modes ===\n")
    
    # Read-only mode
    print("1. Read-only mode:")
    ro_sandbox = sandbox_rs.Sandbox.builder().read_only().build()
    policy = ro_sandbox.policy()
    print(f"   Read access: {policy.has_full_disk_read_access()}")
    print(f"   Write access: {policy.has_full_disk_write_access()}")
    print(f"   Network access: {policy.has_full_network_access()}")
    
    # Workspace-write mode
    print("\n2. Workspace-write mode:")
    ws_sandbox = sandbox_rs.Sandbox.builder().workspace_write().build()
    policy = ws_sandbox.policy()
    print(f"   Read access: {policy.has_full_disk_read_access()}")
    print(f"   Write access: {policy.has_full_disk_write_access()}")
    print(f"   Network access: {policy.has_full_network_access()}")
    
    # Full access mode
    print("\n3. Full access mode:")
    full_sandbox = sandbox_rs.Sandbox.builder().full_access().build()
    policy = full_sandbox.policy()
    print(f"   Read access: {policy.has_full_disk_read_access()}")
    print(f"   Write access: {policy.has_full_disk_write_access()}")
    print(f"   Network access: {policy.has_full_network_access()}")


def demo_builder_pattern():
    """Demonstrate the builder pattern."""
    print("\n=== Builder Pattern ===\n")
    
    # Complex sandbox configuration using builder
    print("Building a complex sandbox configuration (builder)...")
    sandbox = (
        sandbox_rs.Sandbox.builder()
        .workspace_write_with_roots(["/tmp"])  # additional writable roots
        .with_network()
        .env("TEST_VAR", "test_value")
        .cwd("/tmp")  # working directory for sandbox
        .build()
    )
    print(f"Policy: {sandbox.policy()}")
    print(f"Working directory: {sandbox.cwd()}")

    # Build a policy with an embedded working directory and apply via builder
    print("\nBuilding sandbox using policy with embedded working directory...")
    policy = sandbox_rs.SandboxPolicy.workspace_write_with_roots(
        writable_roots=["/tmp/custom"],
        network_access=True,
        working_directory="/tmp",
        exclude_tmpdir_env_var=False,
        exclude_slash_tmp=False,
    )
    sandbox2 = (
        sandbox_rs.Sandbox.builder()
        .policy(policy)
        .build()
    )
    print(f"Policy: {sandbox2.policy()}")
    print(f"Working directory: {sandbox2.cwd()}")


def demo_policy_changes():
    """Demonstrate runtime policy changes."""
    print("\n=== Runtime Policy Changes ===\n")
    
    # Start with read-only
    sandbox = sandbox_rs.Sandbox.builder().read_only().build()
    print(f"Initial policy: {sandbox.policy()}")
    
    # Change to workspace-write
    new_policy = sandbox_rs.SandboxPolicy.workspace_write()
    sandbox.set_policy(new_policy)
    print(f"Updated policy: {sandbox.policy()}")
    
    # Change to full access
    full_policy = sandbox_rs.SandboxPolicy.full_access()
    sandbox.set_policy(full_policy)
    print(f"Final policy: {sandbox.policy()}")


def demo_convenience_functions():
    """Demonstrate convenience functions."""
    print("\n=== Convenience Functions ===\n")
    
    # Using convenience functions
    ro_sandbox = sandbox_rs.create_read_only_sandbox()
    print(f"Read-only sandbox: {ro_sandbox.policy()}")
    
    ws_sandbox = sandbox_rs.create_workspace_write_sandbox(
        cwd="/tmp",
        writable_roots=["/tmp/demo"],
        network_access=True,
    )
    print(f"Workspace-write sandbox: {ws_sandbox.policy()}")
    
    full_sandbox = sandbox_rs.create_full_access_sandbox()
    print(f"Full-access sandbox: {full_sandbox.policy()}")


def demo_process_handling():
    """Demonstrate process handling features."""
    print("\n=== Process Handling ===\n")
    
    sandbox = sandbox_rs.Sandbox.builder().read_only().build()
    
    # Basic process execution
    print("1. Basic process execution:")
    process = sandbox.execute(["echo", "test"])
    print(f"   Process ID: {process.id()}")
    output = process.output()
    print(f"   Exit code: {output.status}")
    
    # Line-based output
    print("\n2. Line-based output:")
    process = sandbox.execute(["echo", "-e", "line1\nline2\nline3"])
    lines = process.stdout_lines()
    print(f"   Number of lines: {len(lines)}")
    for i, line in enumerate(lines, 1):
        print(f"   Line {i}: '{line}'")


def main():
    """Run all demonstrations."""
    print("sandbox-rs Python Bindings Demo")
    print("=" * 40)
    
    try:
        demo_basic_usage()
        demo_sandbox_modes()
        demo_builder_pattern()
        demo_policy_changes()
        demo_convenience_functions()
        demo_process_handling()
        
        print("\n" + "=" * 40)
        print("Demo completed successfully!")
        
    except Exception as e:
        print(f"\nError during demo: {e}")
        import traceback
        traceback.print_exc()
        return 1
    
    return 0


if __name__ == "__main__":
    exit_code = main()
    sys.exit(exit_code)
