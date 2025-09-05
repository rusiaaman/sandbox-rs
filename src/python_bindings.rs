use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use pyo3::prelude::*;
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use tokio::runtime::Runtime;

use crate::{Sandbox as RustSandbox, SandboxBuilder as RustSandboxBuilder, SandboxPolicy as RustSandboxPolicy, SandboxedProcess as RustSandboxedProcess};

/// Python wrapper for SandboxPolicy
#[pyclass]
#[derive(Clone)]
pub struct SandboxPolicy {
    inner: RustSandboxPolicy,
}

#[pymethods]
impl SandboxPolicy {
    /// Create a read-only sandbox policy
    #[staticmethod]
    fn read_only() -> Self {
        Self {
            inner: RustSandboxPolicy::new_read_only_policy(),
        }
    }

    /// Create a workspace-write sandbox policy
    #[staticmethod]
    fn workspace_write() -> Self {
        Self {
            inner: RustSandboxPolicy::new_workspace_write_policy(),
        }
    }

    /// Create a workspace-write sandbox policy with custom options
    ///
    /// Parameters:
    /// - writable_roots: list of additional writable roots besides the working directory
    /// - network_access: optional bool to allow outbound network
    /// - working_directory: optional working directory path to embed in policy
    /// - exclude_tmpdir_env_var: optional bool to exclude $TMPDIR from defaults
    /// - exclude_slash_tmp: optional bool to exclude /tmp from defaults
    #[staticmethod]
    #[pyo3(signature = (
        writable_roots,
        network_access=None,
        working_directory=None,
        exclude_tmpdir_env_var=None,
        exclude_slash_tmp=None,
    ))]
    fn workspace_write_with_roots(
        writable_roots: Vec<String>,
        network_access: Option<bool>,
        working_directory: Option<String>,
        exclude_tmpdir_env_var: Option<bool>,
        exclude_slash_tmp: Option<bool>,
    ) -> Self {
        let writable_roots: Vec<PathBuf> = writable_roots.into_iter().map(PathBuf::from).collect();
        let working_directory = working_directory.map(PathBuf::from);
        Self {
            inner: RustSandboxPolicy::WorkspaceWrite {
                working_directory,
                writable_roots,
                network_access: network_access.unwrap_or(false),
                exclude_tmpdir_env_var: exclude_tmpdir_env_var.unwrap_or(false),
                exclude_slash_tmp: exclude_slash_tmp.unwrap_or(false),
            },
        }
    }

    /// Create a full-access sandbox policy (dangerous)
    #[staticmethod]
    fn full_access() -> Self {
        Self {
            inner: RustSandboxPolicy::DangerFullAccess,
        }
    }

    /// Check if the policy allows full disk read access
    fn has_full_disk_read_access(&self) -> bool {
        self.inner.has_full_disk_read_access()
    }

    /// Check if the policy allows full disk write access
    fn has_full_disk_write_access(&self) -> bool {
        self.inner.has_full_disk_write_access()
    }

    /// Check if the policy allows full network access
    fn has_full_network_access(&self) -> bool {
        self.inner.has_full_network_access()
    }

    fn __str__(&self) -> String {
        format!("{}", self.inner)
    }

    fn __repr__(&self) -> String {
        format!("SandboxPolicy({})", self.inner)
    }
}

/// Process output structure
#[pyclass]
#[derive(Clone)]
pub struct ProcessOutput {
    #[pyo3(get)]
    status: i32,
    #[pyo3(get)]
    stdout: Vec<u8>,
    #[pyo3(get)]
    stderr: Vec<u8>,
}

#[pymethods]
impl ProcessOutput {
    /// Get stdout as string
    fn stdout_str(&self) -> PyResult<String> {
        String::from_utf8(self.stdout.clone())
            .map_err(|e| PyValueError::new_err(format!("Invalid UTF-8 in stdout: {}", e)))
    }

    /// Get stderr as string  
    fn stderr_str(&self) -> PyResult<String> {
        String::from_utf8(self.stderr.clone())
            .map_err(|e| PyValueError::new_err(format!("Invalid UTF-8 in stderr: {}", e)))
    }

    fn __str__(&self) -> String {
        format!("ProcessOutput(status={}, stdout_len={}, stderr_len={})", 
                self.status, self.stdout.len(), self.stderr.len())
    }
}

/// Python wrapper for SandboxedProcess
#[pyclass]
pub struct SandboxedProcess {
    inner: Option<RustSandboxedProcess>,
    runtime: Arc<Runtime>,
}

#[pymethods]
impl SandboxedProcess {
    /// Get the process ID
    fn id(&self) -> Option<u32> {
        self.inner.as_ref()?.id()
    }

    /// Wait for the process to finish and get its exit status
    fn wait(&mut self) -> PyResult<i32> {
        if let Some(mut inner) = self.inner.take() {
            let result = self.runtime.block_on(async move {
                inner.wait().await
            });
            match result {
                Ok(status) => Ok(status.code().unwrap_or(-1)),
                Err(e) => Err(PyRuntimeError::new_err(format!("Failed to wait for process: {}", e))),
            }
        } else {
            Err(PyRuntimeError::new_err("Process already consumed"))
        }
    }

    /// Kill the process
    fn kill(&mut self) -> PyResult<()> {
        if let Some(mut inner) = self.inner.take() {
            let result = self.runtime.block_on(async move {
                inner.kill().await
            });
            match result {
                Ok(()) => Ok(()),
                Err(e) => Err(PyRuntimeError::new_err(format!("Failed to kill process: {}", e))),
            }
        } else {
            Err(PyRuntimeError::new_err("Process already consumed"))
        }
    }

    /// Wait for the process to finish and collect its output
    fn output(&mut self) -> PyResult<ProcessOutput> {
        if let Some(inner) = self.inner.take() {
            let result = self.runtime.block_on(async move {
                inner.output().await
            });
            match result {
                Ok(output) => Ok(ProcessOutput {
                    status: output.status.code().unwrap_or(-1),
                    stdout: output.stdout,
                    stderr: output.stderr,
                }),
                Err(e) => Err(PyRuntimeError::new_err(format!("Failed to get process output: {}", e))),
            }
        } else {
            Err(PyRuntimeError::new_err("Process already consumed"))
        }
    }

    /// Get stdout lines
    fn stdout_lines(&mut self) -> PyResult<Vec<String>> {
        if let Some(mut inner) = self.inner.take() {
            let result = self.runtime.block_on(async move {
                if let Some(mut lines) = inner.stdout_lines() {
                    let mut result = Vec::new();
                    while let Some(line) = lines.next_line().await? {
                        result.push(line);
                    }
                    Ok(result)
                } else {
                    Ok(Vec::new())
                }
            });
            result.map_err(|e: std::io::Error| PyRuntimeError::new_err(format!("Failed to read stdout lines: {}", e)))
        } else {
            Err(PyRuntimeError::new_err("Process already consumed"))
        }
    }

    /// Get stderr lines
    fn stderr_lines(&mut self) -> PyResult<Vec<String>> {
        if let Some(mut inner) = self.inner.take() {
            let result = self.runtime.block_on(async move {
                if let Some(mut lines) = inner.stderr_lines() {
                    let mut result = Vec::new();
                    while let Some(line) = lines.next_line().await? {
                        result.push(line);
                    }
                    Ok(result)
                } else {
                    Ok(Vec::new())
                }
            });
            result.map_err(|e: std::io::Error| PyRuntimeError::new_err(format!("Failed to read stderr lines: {}", e)))
        } else {
            Err(PyRuntimeError::new_err("Process already consumed"))
        }
    }
}

/// Python wrapper for SandboxBuilder
#[pyclass]
pub struct SandboxBuilder {
    inner: RustSandboxBuilder,
}

#[pymethods]
impl SandboxBuilder {
    #[new]
    fn new() -> Self {
        Self {
            inner: RustSandboxBuilder::new(),
        }
    }

    /// Set the sandbox policy
    fn policy<'a>(mut slf: PyRefMut<'a, Self>, policy: &SandboxPolicy) -> PyRefMut<'a, Self> {
        slf.inner = slf.inner.clone().policy(policy.inner.clone());
        slf
    }

    /// Set to read-only mode
    fn read_only(mut slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        slf.inner = slf.inner.clone().read_only();
        slf
    }

    /// Set to workspace-write mode
    fn workspace_write(mut slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        slf.inner = slf.inner.clone().workspace_write();
        slf
    }

    /// Set to workspace-write mode with custom writable roots
    fn workspace_write_with_roots(mut slf: PyRefMut<'_, Self>, writable_roots: Vec<String>) -> PyRefMut<'_, Self> {
        let writable_roots: Vec<PathBuf> = writable_roots.into_iter().map(PathBuf::from).collect();
        slf.inner = slf.inner.clone().workspace_write_with_roots(writable_roots);
        slf
    }

    /// Enable network access (only works with workspace-write mode)
    fn with_network(mut slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        slf.inner = slf.inner.clone().with_network();
        slf
    }

    /// Set to full access mode (no restrictions)
    fn full_access(mut slf: PyRefMut<'_, Self>) -> PyRefMut<'_, Self> {
        slf.inner = slf.inner.clone().full_access();
        slf
    }

    /// Set the working directory
    fn cwd(mut slf: PyRefMut<'_, Self>, cwd: String) -> PyRefMut<'_, Self> {
        slf.inner = slf.inner.clone().cwd(cwd);
        slf
    }

    /// Set an environment variable
    fn env(mut slf: PyRefMut<'_, Self>, key: String, value: String) -> PyRefMut<'_, Self> {
        slf.inner = slf.inner.clone().env(key, value);
        slf
    }

    /// Set multiple environment variables
    fn envs(mut slf: PyRefMut<'_, Self>, vars: HashMap<String, String>) -> PyRefMut<'_, Self> {
        slf.inner = slf.inner.clone().envs(vars);
        slf
    }

    /// Build the sandbox
    fn build(&self) -> PyResult<Sandbox> {
        match self.inner.clone().build() {
            Ok(sandbox) => {
                let runtime = Arc::new(Runtime::new().map_err(|e| {
                    PyRuntimeError::new_err(format!("Failed to create tokio runtime: {}", e))
                })?);
                Ok(Sandbox { inner: sandbox, runtime })
            },
            Err(e) => Err(PyRuntimeError::new_err(format!("Failed to build sandbox: {}", e))),
        }
    }
}

/// Python wrapper for Sandbox
#[pyclass]
pub struct Sandbox {
    inner: RustSandbox,
    runtime: Arc<Runtime>,
}

#[pymethods]
impl Sandbox {
    /// Create a new sandbox builder
    #[staticmethod]
    fn builder() -> SandboxBuilder {
        SandboxBuilder::new()
    }

    /// Get the current sandbox policy
    fn policy(&self) -> SandboxPolicy {
        SandboxPolicy {
            inner: self.inner.policy().clone(),
        }
    }

    /// Update the sandbox policy
    fn set_policy(&mut self, policy: &SandboxPolicy) {
        self.inner.set_policy(policy.inner.clone());
    }

    /// Get the current working directory
    fn cwd(&self) -> String {
        self.inner.cwd().to_string_lossy().to_string()
    }

    /// Set the working directory
    fn set_cwd(&mut self, cwd: String) {
        self.inner.set_cwd(cwd);
    }

    /// Execute a command in the sandbox
    fn execute(&self, command: Vec<String>) -> PyResult<SandboxedProcess> {
        if command.is_empty() {
            return Err(PyValueError::new_err("Command cannot be empty"));
        }

        let sandbox = self.inner.clone();
        let runtime = self.runtime.clone();
        let result = self.runtime.block_on(async move {
            sandbox.execute(command).await
        });

        match result {
            Ok(process) => Ok(SandboxedProcess {
                inner: Some(process),
                runtime,
            }),
            Err(e) => Err(PyRuntimeError::new_err(format!("Failed to execute command: {}", e))),
        }
    }

    /// Execute a shell command in the sandbox
    fn execute_shell(&self, command: String) -> PyResult<SandboxedProcess> {
        let sandbox = self.inner.clone();
        let runtime = self.runtime.clone();
        let result = self.runtime.block_on(async move {
            sandbox.execute_shell(&command).await
        });

        match result {
            Ok(process) => Ok(SandboxedProcess {
                inner: Some(process),
                runtime,
            }),
            Err(e) => Err(PyRuntimeError::new_err(format!("Failed to execute shell command: {}", e))),
        }
    }
}

impl Clone for RustSandbox {
    fn clone(&self) -> Self {
        // Create a new sandbox with the same configuration
        RustSandbox::builder()
            .policy(self.policy().clone())
            .cwd(self.cwd())
            .build()
            .expect("Failed to clone sandbox")
    }
}

/// Register the Python module
pub fn register_module(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Sandbox>()?;
    m.add_class::<SandboxBuilder>()?;
    m.add_class::<SandboxPolicy>()?;
    m.add_class::<SandboxedProcess>()?;
    m.add_class::<ProcessOutput>()?;
    
    // Add module-level convenience functions
    m.add_function(wrap_pyfunction!(create_read_only_sandbox, m)?)?;
    m.add_function(wrap_pyfunction!(create_workspace_write_sandbox, m)?)?;
    m.add_function(wrap_pyfunction!(create_full_access_sandbox, m)?)?;
    
    Ok(())
}

/// Convenience function to create a read-only sandbox
#[pyfunction]
#[pyo3(signature = (cwd=None, env=None))]
fn create_read_only_sandbox(
    cwd: Option<String>,
    env: Option<HashMap<String, String>>,
) -> PyResult<Sandbox> {
    let runtime = Arc::new(Runtime::new().map_err(|e| {
        PyRuntimeError::new_err(format!("Failed to create tokio runtime: {}", e))
    })?);
    let mut builder = RustSandbox::builder().read_only();
    if let Some(cwd) = cwd { builder = builder.cwd(cwd); }
    if let Some(env) = env { builder = builder.envs(env); }
    match builder.build() {
        Ok(sandbox) => Ok(Sandbox { inner: sandbox, runtime }),
        Err(e) => Err(PyRuntimeError::new_err(format!("Failed to create read-only sandbox: {}", e))),
    }
}

/// Convenience function to create a workspace-write sandbox
#[pyfunction]
#[pyo3(signature = (cwd=None, writable_roots=None, network_access=None, exclude_tmpdir_env_var=None, exclude_slash_tmp=None, env=None))]
fn create_workspace_write_sandbox(
    cwd: Option<String>,
    writable_roots: Option<Vec<String>>,
    network_access: Option<bool>,
    exclude_tmpdir_env_var: Option<bool>,
    exclude_slash_tmp: Option<bool>,
    env: Option<HashMap<String, String>>,
) -> PyResult<Sandbox> {
    let runtime = Arc::new(Runtime::new().map_err(|e| {
        PyRuntimeError::new_err(format!("Failed to create tokio runtime: {}", e))
    })?);
    let mut builder = RustSandbox::builder().workspace_write();
    if let Some(cwd) = &cwd { builder = builder.cwd(cwd); }
    if let Some(env) = env { builder = builder.envs(env); }
    if let Some(roots) = writable_roots {
        let roots: Vec<PathBuf> = roots.into_iter().map(PathBuf::from).collect();
        builder = builder.workspace_write_with_roots(roots);
    }
    // Apply policy-level options if provided
    if network_access.unwrap_or(false) {
        builder = builder.with_network();
    }
    // For exclude flags and embedding working directory into policy, construct a policy if any non-default provided
    if exclude_tmpdir_env_var.is_some() || exclude_slash_tmp.is_some() {
        let policy = RustSandboxPolicy::WorkspaceWrite {
            working_directory: cwd.clone().map(PathBuf::from),
            writable_roots: vec![],
            network_access: network_access.unwrap_or(false),
            exclude_tmpdir_env_var: exclude_tmpdir_env_var.unwrap_or(false),
            exclude_slash_tmp: exclude_slash_tmp.unwrap_or(false),
        };
        builder = builder.policy(policy);
    }
    match builder.build() {
        Ok(sandbox) => Ok(Sandbox { inner: sandbox, runtime }),
        Err(e) => Err(PyRuntimeError::new_err(format!("Failed to create workspace-write sandbox: {}", e))),
    }
}

/// Convenience function to create a full-access sandbox
#[pyfunction]
#[pyo3(signature = (cwd=None, env=None))]
fn create_full_access_sandbox(
    cwd: Option<String>,
    env: Option<HashMap<String, String>>,
) -> PyResult<Sandbox> {
    let runtime = Arc::new(Runtime::new().map_err(|e| {
        PyRuntimeError::new_err(format!("Failed to create tokio runtime: {}", e))
    })?);
    let mut builder = RustSandbox::builder().full_access();
    if let Some(cwd) = cwd { builder = builder.cwd(cwd); }
    if let Some(env) = env { builder = builder.envs(env); }
    match builder.build() {
        Ok(sandbox) => Ok(Sandbox { inner: sandbox, runtime }),
        Err(e) => Err(PyRuntimeError::new_err(format!("Failed to create full-access sandbox: {}", e))),
    }
}
