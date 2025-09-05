use std::process::ExitStatus;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdout};

/// A handle to a sandboxed process.
pub struct SandboxedProcess {
    child: Child,
}

impl SandboxedProcess {
    pub(crate) fn new(child: Child) -> Self {
        Self { child }
    }

    /// Get the process ID.
    pub fn id(&self) -> Option<u32> {
        self.child.id()
    }

    /// Wait for the process to finish and get its exit status.
    pub async fn wait(&mut self) -> std::io::Result<ExitStatus> {
        self.child.wait().await
    }

    /// Kill the process.
    pub async fn kill(&mut self) -> std::io::Result<()> {
        self.child.kill().await
    }

    /// Wait for the process to finish and collect its output.
    pub async fn output(self) -> std::io::Result<std::process::Output> {
        self.child.wait_with_output().await
    }

    /// Get stdout as an async line reader.
    pub fn stdout_lines(&mut self) -> Option<tokio::io::Lines<BufReader<ChildStdout>>> {
        self.child.stdout.take().map(|stdout| {
            BufReader::new(stdout).lines()
        })
    }

    /// Get stderr as an async line reader.
    pub fn stderr_lines(&mut self) -> Option<tokio::io::Lines<BufReader<ChildStderr>>> {
        self.child.stderr.take().map(|stderr| {
            BufReader::new(stderr).lines()
        })
    }

    /// Take stdout (can only be called once).
    pub fn take_stdout(&mut self) -> Option<ChildStdout> {
        self.child.stdout.take()
    }

    /// Take stderr (can only be called once).
    pub fn take_stderr(&mut self) -> Option<ChildStderr> {
        self.child.stderr.take()
    }
}
