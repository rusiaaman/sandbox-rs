"""
sandbox-rs: Cross-platform sandboxing library for Python

This module provides Python bindings for the sandbox-rs Rust library,
allowing you to execute commands in sandboxed environments with fine-grained
permission control.

Features:
- Cross-platform sandboxing (macOS Seatbelt, Linux Landlock+seccomp)
- Multiple sandbox modes (read-only, workspace-write, full-access)
- Async support built on tokio
- Stream processing for stdout/stderr
- Runtime policy changes
"""

from .sandbox_rs import (
    Sandbox,
    SandboxBuilder,
    SandboxPolicy,
    SandboxedProcess,
    create_read_only_sandbox,
    create_workspace_write_sandbox,
    create_full_access_sandbox,
)

__version__ = "0.1.0"
__author__ = "sandbox-rs contributors"
__email__ = ""
__license__ = "MIT OR Apache-2.0"

__all__ = [
    "Sandbox",
    "SandboxBuilder",
    "SandboxPolicy",
    "SandboxedProcess",
    "create_read_only_sandbox",
    "create_workspace_write_sandbox",
    "create_full_access_sandbox",
]
