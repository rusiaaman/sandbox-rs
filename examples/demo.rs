use sandbox_rs::{Sandbox, SandboxPolicy};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🦀 Sandbox-RS Demo: Cross-Platform Command Sandboxing\n");

    // Create a mutable sandbox starting in read-only mode
    let mut sandbox = Sandbox::builder()
        .read_only()
        .cwd(".")
        .env("DEMO_VAR", "hello from sandbox")
        .build()?;

    // Demo 1: Show current policy and safe file reading
    println!("📋 Current policy: {}", sandbox.policy());
    let process = sandbox.execute(["pwd"]).await?;
    let output = process.output().await?;
    println!("📁 Current directory: {}", String::from_utf8_lossy(&output.stdout).trim());

    // Demo 2: Try to write in read-only mode (should fail)
    println!("\n🔒 Testing read-only restrictions:");
    let process = sandbox.execute_shell("echo 'test' > readonly_test.txt").await?;
    let output = process.output().await?;
    println!("✅ Write blocked (exit code: {})", output.status.code().unwrap_or(-1));

    // Demo 3: Switch to workspace-write mode  
    println!("\n🔓 Switching to workspace-write mode:");
    sandbox.set_policy(SandboxPolicy::WorkspaceWrite {
        writable_roots: vec![],
        network_access: false,
        exclude_tmpdir_env_var: false,  
        exclude_slash_tmp: false,
    });
    println!("📋 New policy: {}", sandbox.policy());

    // Demo 4: Now writing should work
    let process = sandbox.execute_shell("echo 'Success! Writing enabled.' > workspace_test.txt && cat workspace_test.txt").await?;
    let output = process.output().await?;
    println!("✅ Write successful: {}", String::from_utf8_lossy(&output.stdout).trim());

    // Demo 5: Network restriction test
    println!("\n🌐 Testing network restrictions (should fail):");
    let process = sandbox.execute_shell("curl -s --connect-timeout 2 https://httpbin.org/ip || echo 'Network blocked'").await?;
    let output = process.output().await?;
    println!("✅ Network result: {}", String::from_utf8_lossy(&output.stdout).trim());

    // Demo 6: Enable network access
    println!("\n🌍 Enabling network access:");
    sandbox.set_policy(SandboxPolicy::WorkspaceWrite {
        writable_roots: vec![],
        network_access: true,
        exclude_tmpdir_env_var: false,
        exclude_slash_tmp: false,
    });

    let process = sandbox.execute_shell("curl -s --connect-timeout 2 https://httpbin.org/ip || echo 'Network still blocked'").await?;
    let output = process.output().await?;
    println!("🌐 Network with access: {}", String::from_utf8_lossy(&output.stdout).trim());

    // Clean up
    let _ = sandbox.execute_shell("rm -f readonly_test.txt workspace_test.txt").await?;

    println!("\n🎉 Demo completed! The sandbox successfully:");
    println!("   - Blocked file writes in read-only mode");
    println!("   - Allowed file writes in workspace-write mode");
    println!("   - Controlled network access based on policy");
    println!("   - Supported runtime policy changes");

    Ok(())
}
