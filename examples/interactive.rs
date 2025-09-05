use sandbox_rs::{Sandbox, SandboxPolicy};
use std::io::{self, Write};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Interactive Sandbox Demo ===");
    println!("Commands: read-only, workspace, full-access, run <cmd>, quit");
    
    let mut sandbox = Sandbox::builder().read_only().build()?;
    
    loop {
        print!("\nsandbox-rs ({})> ", sandbox.policy());
        io::stdout().flush()?;
        
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();
        
        match input {
            "quit" | "exit" => break,
            "read-only" => {
                sandbox.set_policy(SandboxPolicy::ReadOnly);
                println!("Switched to read-only mode");
            }
            "workspace" => {
                sandbox.set_policy(SandboxPolicy::new_workspace_write_policy());
                println!("Switched to workspace-write mode");
            }
            "full-access" => {
                sandbox.set_policy(SandboxPolicy::DangerFullAccess);
                println!("Switched to full-access mode (dangerous!)");
            }
            cmd if cmd.starts_with("run ") => {
                let command = &cmd[4..];
                println!("Executing: {}", command);
                
                match sandbox.execute_shell(command).await {
                    Ok(process) => {
                        let output = process.output().await?;
                        println!("Exit code: {}", output.status);
                        if !output.stdout.is_empty() {
                            println!("Stdout:\n{}", String::from_utf8_lossy(&output.stdout));
                        }
                        if !output.stderr.is_empty() {
                            println!("Stderr:\n{}", String::from_utf8_lossy(&output.stderr));
                        }
                    }
                    Err(e) => {
                        println!("Error: {}", e);
                    }
                }
            }
            "" => continue,
            _ => {
                println!("Unknown command. Available commands:");
                println!("  read-only    - Switch to read-only mode");
                println!("  workspace    - Switch to workspace-write mode");
                println!("  full-access  - Switch to full-access mode");
                println!("  run <cmd>    - Execute a shell command");
                println!("  quit         - Exit");
            }
        }
    }
    
    println!("Goodbye!");
    Ok(())
}
