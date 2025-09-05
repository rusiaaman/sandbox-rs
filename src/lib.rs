pub mod sandbox;
pub mod policy;
pub mod process;

#[cfg(target_os = "macos")]
pub mod seatbelt;

#[cfg(target_os = "linux")]
pub mod landlock;

#[cfg(feature = "python")]
pub mod python_bindings;

pub use sandbox::{Sandbox, SandboxBuilder};
pub use policy::SandboxPolicy;
pub use process::SandboxedProcess;

#[cfg(feature = "python")]
use pyo3::prelude::*;

/// Python module for sandbox-rs
#[cfg(feature = "python")]
#[pymodule]
fn sandbox_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    python_bindings::register_module(m)
}
