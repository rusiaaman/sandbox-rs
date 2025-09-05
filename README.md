# sandbox-rs

A cross-platform Rust library for executing commands in sandboxed environments with fine-grained permission control.

## Features

- **Cross-platform sandboxing**: Uses macOS Seatbelt on macOS and Landlock+seccomp on Linux
- **Multiple sandbox modes**: read-only, workspace-write, or full-access
- **Intuitive builder API**: Easy-to-use builder pattern for sandbox configuration
- **Runtime policy changes**: Modify sandbox policies at runtime
- **Async support**: Built on tokio for non-blocking process execution
- **Stream processing**: Access stdout/stderr as async line streams

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
sandbox-rs = "0.1.0"
tokio = { version = "1.0", features = ["full"] }
```

## Basic Usage

```rust
use sandbox_rs::Sandbox;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a read-only sandbox
    let sandbox = Sandbox::builder()
        .read_only()
        .build()?;

    // Execute a command
    let mut process = sandbox.execute(["ls", "-la"]).await?;
    let output = process.output().await?;
    
    println!("Exit code: {}", output.status);
    println!("Output: {}", String::from_utf8_lossy(&output.stdout));
    
    Ok(())
}
```

## Sandbox Modes

### Read-Only Mode
Allows reading files from the entire filesystem but prevents any writes:

```rust
let sandbox = Sandbox::builder()
    .read_only()
    .build()?;
```

### Workspace-Write Mode
Allows reading the entire filesystem and writing to the current working directory and temp directories:

```rust
let sandbox = Sandbox::builder()
    .workspace_write()
    .build()?;

// With custom writable directories
let sandbox = Sandbox::builder()
    .workspace_write_with_roots(vec![
        PathBuf::from("/path/to/writable1"),
        PathBuf::from("/path/to/writable2"),
    ])
    .with_network()  // Enable network access
    .build()?;
```

### Full Access Mode
No restrictions (use with caution):

```rust
let sandbox = Sandbox::builder()
    .full_access()
    .build()?;
```

## Advanced Usage

### Runtime Policy Changes

```rust
let mut sandbox = Sandbox::builder().read_only().build()?;

// Later, change to workspace-write mode
sandbox.set_policy(SandboxPolicy::new_workspace_write_policy());
```

### Streaming Output

```rust
let mut process = sandbox.execute(["tail", "-f", "/var/log/system.log"]).await?;

if let Some(mut lines) = process.stdout_lines() {
    while let Some(line) = lines.next_line().await? {
        println!("Log: {}", line);
    }
}
```

### Shell Commands

```rust
let mut process = sandbox.execute_shell("find . -name '*.rs' | head -10").await?;
let output = process.output().await?;
```

## Platform Support

| Platform | Sandbox Technology | Status |
|----------|-------------------|--------|
| macOS 12+ | Apple Seatbelt | ✅ Supported |
| Linux | Landlock + seccomp | ✅ Supported |
| Windows | None (planned) | ❌ No sandboxing |
| Other Unix | None | ❌ No sandboxing |

On unsupported platforms, commands execute normally without sandboxing.

## Security Features

### File System Access Control
- **Read restrictions**: Control which parts of the filesystem can be read
- **Write restrictions**: Limit write access to specific directories
- **VCS protection**: Automatically protects `.git` directories from modification

### Network Access Control
- **Network blocking**: Prevent all network access by default
- **Unix sockets allowed**: Local IPC remains functional
- **Fine-grained control**: Enable network access per sandbox instance

## Examples

Run the examples to see sandbox-rs in action:

```bash
# Basic usage examples
cargo run --example basic_usage

# Interactive sandbox shell
cargo run --example interactive
```

## How It Works

### macOS (Seatbelt)
Uses Apple's Seatbelt framework via `sandbox-exec` to create a security profile that:
- Starts with "deny default"
- Selectively allows file operations based on policy
- Controls network access through system calls
- Protects against privilege escalation

### Linux (Landlock + seccomp)
Combines two Linux security frameworks:
- **Landlock**: Controls filesystem access at the path level
- **seccomp**: Filters system calls to block network operations
- Applied using `pre_exec` hooks to affect only child processes

## Limitations

- **Root privileges**: Some sandbox features require appropriate capabilities
- **Container environments**: May not work in heavily restricted containers
- **Performance**: Slight overhead due to system call filtering
- **Platform-specific**: Feature availability varies by platform

## Contributing

Contributions welcome! Please read our [Contributing Guidelines](CONTRIBUTING.md).

## License

Licensed under either of:
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))  
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.
