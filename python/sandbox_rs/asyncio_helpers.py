"""
Asyncio helper functions for sandbox-rs Python bindings.

This module provides convenient async wrappers and utilities for working
with sandboxed processes in async Python code.
"""

import asyncio
from typing import Dict, List, Optional, Tuple, Union
from .sandbox_rs import Sandbox, SandboxedProcess


class AsyncSandbox:
    """
    High-level async wrapper for Sandbox operations.
    
    This class provides convenient methods for common sandbox operations
    with proper async/await support.
    """
    
    def __init__(self, sandbox: Sandbox):
        self.sandbox = sandbox
    
    @classmethod
    def read_only(cls) -> "AsyncSandbox":
        """Create a read-only sandbox."""
        return cls(Sandbox.builder().read_only().build())
    
    @classmethod
    def workspace_write(cls) -> "AsyncSandbox":
        """Create a workspace-write sandbox."""
        return cls(Sandbox.builder().workspace_write().build())
    
    @classmethod 
    def workspace_write_with_roots(cls, writable_roots: List[str], network_access: bool = False) -> "AsyncSandbox":
        """Create a workspace-write sandbox with custom writable roots."""
        builder = Sandbox.builder().workspace_write_with_roots(writable_roots)
        if network_access:
            builder = builder.with_network()
        return cls(builder.build())
    
    @classmethod
    def full_access(cls) -> "AsyncSandbox":
        """Create a full-access sandbox (dangerous)."""
        return cls(Sandbox.builder().full_access().build())
    
    async def execute(self, command: List[str]) -> "AsyncProcess":
        """Execute a command and return an async process wrapper."""
        process = await self.sandbox.execute(command)
        return AsyncProcess(process)
    
    async def execute_shell(self, command: str) -> "AsyncProcess":
        """Execute a shell command and return an async process wrapper."""
        process = await self.sandbox.execute_shell(command)
        return AsyncProcess(process)
    
    async def run(self, command: Union[List[str], str]) -> Dict[str, Union[int, bytes]]:
        """
        Execute a command and wait for completion, returning output.
        
        Args:
            command: Command to execute (list of strings or shell command string)
            
        Returns:
            Dictionary with 'status', 'stdout', and 'stderr' keys
        """
        if isinstance(command, str):
            process = await self.execute_shell(command)
        else:
            process = await self.execute(command)
        
        return await process.output()
    
    async def run_lines(self, command: Union[List[str], str]) -> Tuple[List[str], List[str]]:
        """
        Execute a command and return stdout/stderr as lists of lines.
        
        Args:
            command: Command to execute (list of strings or shell command string)
            
        Returns:
            Tuple of (stdout_lines, stderr_lines)
        """
        if isinstance(command, str):
            process = await self.execute_shell(command)
        else:
            process = await self.execute(command)
        
        stdout_lines = await process.stdout_lines()
        stderr_lines = await process.stderr_lines()
        
        return stdout_lines, stderr_lines


class AsyncProcess:
    """
    Async wrapper for SandboxedProcess.
    
    Provides convenient async methods for process interaction.
    """
    
    def __init__(self, process: SandboxedProcess):
        self.process = process
    
    @property
    def pid(self) -> Optional[int]:
        """Get the process ID."""
        return self.process.id()
    
    async def wait(self) -> int:
        """Wait for the process to complete and return exit code."""
        return await self.process.wait()
    
    async def kill(self) -> None:
        """Kill the process."""
        await self.process.kill()
    
    async def output(self) -> Dict[str, Union[int, bytes]]:
        """Get the complete output from the process."""
        return await self.process.output()
    
    async def stdout_lines(self) -> List[str]:
        """Get stdout as a list of lines."""
        return await self.process.stdout_lines()
    
    async def stderr_lines(self) -> List[str]:
        """Get stderr as a list of lines."""
        return await self.process.stderr_lines()


async def quick_run(
    command: Union[List[str], str], 
    mode: str = "read_only",
    writable_roots: Optional[List[str]] = None,
    network_access: bool = False
) -> Dict[str, Union[int, bytes]]:
    """
    Quick utility to run a command in a sandbox.
    
    Args:
        command: Command to execute
        mode: Sandbox mode ("read_only", "workspace_write", "full_access")
        writable_roots: Additional writable directories (for workspace_write mode)
        network_access: Enable network access (for workspace_write mode)
        
    Returns:
        Dictionary with command output
    """
    if mode == "read_only":
        sandbox = AsyncSandbox.read_only()
    elif mode == "workspace_write":
        if writable_roots:
            sandbox = AsyncSandbox.workspace_write_with_roots(writable_roots, network_access)
        else:
            sandbox = AsyncSandbox.workspace_write()
    elif mode == "full_access":
        sandbox = AsyncSandbox.full_access()
    else:
        raise ValueError(f"Unknown sandbox mode: {mode}")
    
    return await sandbox.run(command)


async def quick_run_lines(
    command: Union[List[str], str], 
    mode: str = "read_only",
    writable_roots: Optional[List[str]] = None,
    network_access: bool = False
) -> Tuple[List[str], List[str]]:
    """
    Quick utility to run a command in a sandbox and get line output.
    
    Args:
        command: Command to execute
        mode: Sandbox mode ("read_only", "workspace_write", "full_access")
        writable_roots: Additional writable directories (for workspace_write mode)
        network_access: Enable network access (for workspace_write mode)
        
    Returns:
        Tuple of (stdout_lines, stderr_lines)
    """
    if mode == "read_only":
        sandbox = AsyncSandbox.read_only()
    elif mode == "workspace_write":
        if writable_roots:
            sandbox = AsyncSandbox.workspace_write_with_roots(writable_roots, network_access)
        else:
            sandbox = AsyncSandbox.workspace_write()
    elif mode == "full_access":
        sandbox = AsyncSandbox.full_access()
    else:
        raise ValueError(f"Unknown sandbox mode: {mode}")
    
    return await sandbox.run_lines(command)
