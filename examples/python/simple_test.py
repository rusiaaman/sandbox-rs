#!/usr/bin/env python3
"""
Simple test for sandbox-rs Python bindings.
"""

import sys

# Test basic import
try:
    import sandbox_rs

    print("✓ Successfully imported sandbox_rs")
except ImportError as e:
    print(f"✗ Failed to import sandbox_rs: {e}")
    sys.exit(1)

# Test creating a sandbox
try:
    sandbox = sandbox_rs.Sandbox.builder().read_only().build()
    print("✓ Successfully created read-only sandbox")

    print(f"  Current working directory: {sandbox.cwd()}")
    print(f"  Policy: {sandbox.policy()}")
    print(
        f"  Policy has full disk read access: {sandbox.policy().has_full_disk_read_access()}"
    )
    print(
        f"  Policy has full disk write access: {sandbox.policy().has_full_disk_write_access()}"
    )
    print(
        f"  Policy has full network access: {sandbox.policy().has_full_network_access()}"
    )

except Exception as e:
    print(f"✗ Failed to create sandbox: {e}")
    import traceback

    traceback.print_exc()
    sys.exit(1)

# Test executing a simple command
try:
    print("\n--- Testing command execution ---")
    process = sandbox.execute(["echo", "Hello from Python sandbox!"])
    print("✓ Successfully started process")

    output = process.output()
    print(f"✓ Process completed with exit code: {output.status}")
    stdout_text = output.stdout_str()
    print(f"  Stdout: '{stdout_text.strip()}'")

    if output.stderr:
        stderr_text = output.stderr_str()
        print(f"  Stderr: '{stderr_text.strip()}'")

except Exception as e:
    print(f"✗ Failed to execute command: {e}")
    import traceback

    traceback.print_exc()
    sys.exit(1)

# Test shell command
try:
    print("\n--- Testing shell command execution ---")
    process = sandbox.execute_shell("echo 'Shell command works!' && pwd")
    output = process.output()
    print(f"✓ Shell command completed with exit code: {output.status}")
    stdout_text = output.stdout_str()
    print(f"  Output: '{stdout_text.strip()}'")

except Exception as e:
    print(f"✗ Failed to execute shell command: {e}")
    import traceback

    traceback.print_exc()
    sys.exit(1)

# Test different sandbox modes
try:
    print("\n--- Testing different sandbox modes ---")

    # Workspace write sandbox with explicit cwd via convenience function
    ws_sandbox = sandbox_rs.create_workspace_write_sandbox(
        cwd="/tmp",
        writable_roots=["/tmp/simple_test"],
        network_access=True,
    )
    print("✓ Created workspace-write sandbox")
    print(f"  Policy: {ws_sandbox.policy()}")
    process = ws_sandbox.execute_shell("echo 'Shell command works!' >../out")
    output = process.output()
    print(f"✓ Shell command completed with exit code: {output.status}")
    stdout_text = output.stdout_str()
    # Also constructing a policy with an embedded working directory
    pol = sandbox_rs.SandboxPolicy.workspace_write_with_roots(
        writable_roots=["/tmp/simple_test/pol"],
        network_access=True,
        working_directory="/tmp",
    )
    sb_from_pol = sandbox_rs.Sandbox.builder().policy(pol).build()
    print(f"  Embedded working directory policy: {sb_from_pol.policy()}")

    # Full access sandbox
    full_sandbox = sandbox_rs.Sandbox.builder().full_access().build()
    print("✓ Created full-access sandbox")
    print(f"  Policy: {full_sandbox.policy()}")

    # Using convenience functions
    conv_sandbox = sandbox_rs.create_read_only_sandbox()
    print("✓ Created sandbox using convenience function")
    print(f"  Policy: {conv_sandbox.policy()}")

except Exception as e:
    print(f"✗ Failed to test sandbox modes: {e}")
    import traceback

    traceback.print_exc()
    sys.exit(1)

print("\n✓ All tests passed! Python bindings are working correctly.")
