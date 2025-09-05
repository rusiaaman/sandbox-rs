use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::policy::SandboxPolicy;
use crate::process::SandboxedProcess;

#[derive(Debug, thiserror::Error)]
pub enum SandboxError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[cfg(target_os = "linux")]
    #[error("Linux sandbox error: {0}")]
    LinuxSandbox(#[from] crate::landlock::SandboxError),
}

/// A sandbox environment for executing commands with restricted privileges.
pub struct Sandbox {
    policy: SandboxPolicy,
    cwd: PathBuf,
    env: HashMap<String, String>,
}

/// Builder for creating sandbox instances.
#[derive(Clone)]
pub struct SandboxBuilder {
    policy: Option<SandboxPolicy>,
    cwd: Option<PathBuf>,
    env: HashMap<String, String>,
}

impl SandboxBuilder {
    pub fn new() -> Self {
        Self {
            policy: None,
            cwd: None,
            env: HashMap::new(),
        }
    }

    /// Set the sandbox policy.
    pub fn policy(mut self, policy: SandboxPolicy) -> Self {
        self.policy = Some(policy);
        self
    }

    /// Set to read-only mode.
    pub fn read_only(mut self) -> Self {
        self.policy = Some(SandboxPolicy::ReadOnly);
        self
    }

    /// Set to workspace-write mode with default settings.
    pub fn workspace_write(mut self) -> Self {
        self.policy = Some(SandboxPolicy::new_workspace_write_policy());
        self
    }

    /// Set to workspace-write mode with custom writable roots.
    pub fn workspace_write_with_roots(mut self, writable_roots: Vec<PathBuf>) -> Self {
        self.policy = Some(SandboxPolicy::WorkspaceWrite {
            working_directory: None,
            writable_roots,
            network_access: false,
            exclude_tmpdir_env_var: false,
            exclude_slash_tmp: false,
        });
        self
    }

    /// Enable network access (only works with workspace-write mode).
    pub fn with_network(mut self) -> Self {
        if let Some(SandboxPolicy::WorkspaceWrite { ref mut network_access, .. }) = self.policy {
            *network_access = true;
        }
        self
    }

    /// Set to full access mode (no restrictions).
    pub fn full_access(mut self) -> Self {
        self.policy = Some(SandboxPolicy::DangerFullAccess);
        self
    }

    /// Set the working directory.
    pub fn cwd<P: AsRef<Path>>(mut self, cwd: P) -> Self {
        self.cwd = Some(cwd.as_ref().to_path_buf());
        self
    }

    /// Set an environment variable.
    pub fn env<K: Into<String>, V: Into<String>>(mut self, key: K, value: V) -> Self {
        self.env.insert(key.into(), value.into());
        self
    }

    /// Set multiple environment variables.
    pub fn envs<I, K, V>(mut self, vars: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        for (key, value) in vars {
            self.env.insert(key.into(), value.into());
        }
        self
    }

    /// Build the sandbox.
    pub fn build(self) -> Result<Sandbox, SandboxError> {
        let policy = self.policy.unwrap_or(SandboxPolicy::ReadOnly);
        let cwd = self.cwd.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
        
        let mut env = std::env::vars().collect::<HashMap<String, String>>();
        env.extend(self.env);

        Ok(Sandbox { policy, cwd, env })
    }
}

impl Default for SandboxBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl Sandbox {
    /// Create a new sandbox builder.
    pub fn builder() -> SandboxBuilder {
        SandboxBuilder::new()
    }

    /// Get the current sandbox policy.
    pub fn policy(&self) -> &SandboxPolicy {
        &self.policy
    }

    /// Update the sandbox policy.
    pub fn set_policy(&mut self, policy: SandboxPolicy) {
        self.policy = policy;
    }

    /// Get the current working directory.
    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    /// Set the working directory.
    pub fn set_cwd<P: AsRef<Path>>(&mut self, cwd: P) {
        self.cwd = cwd.as_ref().to_path_buf();
    }

    /// Execute a command in the sandbox.
    pub async fn execute<I, S>(&self, command: I) -> Result<SandboxedProcess, SandboxError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let command: Vec<String> = command.into_iter().map(|s| s.as_ref().to_string()).collect();
        
        if command.is_empty() {
            return Err(SandboxError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "Command cannot be empty"
            )));
        }

        let child = self.spawn_command(command).await?;
        Ok(SandboxedProcess::new(child))
    }

    /// Execute a shell command in the sandbox.
    pub async fn execute_shell(&self, command: &str) -> Result<SandboxedProcess, SandboxError> {
        let shell_command = if cfg!(windows) {
            vec!["cmd".to_string(), "/C".to_string(), command.to_string()]
        } else {
            vec!["sh".to_string(), "-c".to_string(), command.to_string()]
        };

        let child = self.spawn_command(shell_command).await?;
        Ok(SandboxedProcess::new(child))
    }

    async fn spawn_command(&self, command: Vec<String>) -> Result<tokio::process::Child, SandboxError> {
        #[cfg(target_os = "macos")]
        {
            crate::seatbelt::spawn_command_under_seatbelt(
                command,
                &self.policy,
                self.cwd.clone(),
                self.env.clone(),
            ).await.map_err(SandboxError::Io)
        }

        #[cfg(target_os = "linux")]
        {
            crate::landlock::spawn_command_under_linux_sandbox(
                command,
                &self.policy,
                self.cwd.clone(),
                self.env.clone(),
            ).await.map_err(SandboxError::Io)
        }

        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        {
            // Fallback for unsupported platforms - no sandboxing
            let mut cmd = tokio::process::Command::new(&command[0]);
            if command.len() > 1 {
                cmd.args(&command[1..]);
            }
            cmd.current_dir(&self.cwd)
               .envs(&self.env)
               .spawn()
               .map_err(SandboxError::Io)
        }
    }
}
