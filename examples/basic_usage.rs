use sandbox_rs::{Sandbox, SandboxPolicy};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Sandbox-RS Basic Usage Examples ===\n");

    // Example 1: Read-only sandbox
    println!("1. Read-only sandbox:");
    let sandbox = Sandbox::builder()
        .read_only()
        .build()?;
        
    let process = sandbox.execute(["ls", "-la"]).await?;
    let output = process.output().await?;
    println!("Exit code: {}", output.status);
    println!("Stdout:\n{}", String::from_utf8_lossy(&output.stdout));

    // Example 2: Workspace-write sandbox  
    println!("\n2. Workspace-write sandbox:");
    let sandbox = Sandbox::builder()
        .workspace_write()
        .build()?;
        
    let process = sandbox.execute_shell("echo 'Hello from sandbox' > test_file.txt && cat test_file.txt").await?;
    let output = process.output().await?;
    println!("Exit code: {}", output.status);
    println!("Stdout:\n{}", String::from_utf8_lossy(&output.stdout));

    // Example 3: Interactive process with line streaming
    println!("\n3. Interactive process with line streaming:");
    let sandbox = Sandbox::builder()
        .read_only()
        .build()?;
        
    let mut process = sandbox.execute(["echo", "-e", "line1\\nline2\\nline3"]).await?;
    
    if let Some(mut lines) = process.stdout_lines() {
        while let Some(line) = lines.next_line().await? {
            println!("Received line: {}", line);
        }
    }
    
    process.wait().await?;

    // Example 4: Change sandbox policy at runtime
    println!("\n4. Changing sandbox policy at runtime:");
    let mut sandbox = Sandbox::builder()
        .read_only()
        .build()?;
    
    println!("Current policy: {}", sandbox.policy());
    
    // Try to write (should fail in read-only)
    let process = sandbox.execute_shell("echo 'test' > /tmp/should_fail.txt").await?;
    let output = process.output().await?;
    println!("Write attempt in read-only mode - Exit code: {}", output.status);
    
    // Change to workspace-write
    sandbox.set_policy(SandboxPolicy::new_workspace_write_policy());
    println!("New policy: {}", sandbox.policy());
    
    // Try to write again (should succeed)
    let process = sandbox.execute_shell("echo 'success' > test_write.txt && cat test_write.txt").await?;
    let output = process.output().await?;
    println!("Write attempt in workspace-write mode - Exit code: {}", output.status);
    println!("Stdout:\n{}", String::from_utf8_lossy(&output.stdout));

    println!("\n=== Examples completed ===");
    Ok(())
}
