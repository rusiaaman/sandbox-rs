use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use tokio::process::Child;

use crate::policy::SandboxPolicy;

#[derive(Debug, thiserror::Error)]
pub enum SandboxError {
    #[error("Landlock restriction failed")]
    LandlockRestrict,
    #[error("Seccomp error: {0}")]
    Seccomp(#[from] seccompiler::Error),
    #[error("Landlock error: {0}")]
    Landlock(#[from] landlock::RulesetError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, SandboxError>;

pub async fn spawn_command_under_linux_sandbox(
    command: Vec<String>,
    sandbox_policy: &SandboxPolicy,
    cwd: PathBuf,
    env: HashMap<String, String>,
) -> std::io::Result<Child> {
    // Apply sandbox restrictions in a separate thread
    let policy_clone = sandbox_policy.clone();
    let cwd_clone = cwd.clone();
    
    let mut cmd = tokio::process::Command::new(&command[0]);
    if command.len() > 1 {
        cmd.args(&command[1..]);
    }
    
    cmd.current_dir(&cwd)
       .envs(env)
       .env("SANDBOX_RS", "landlock");

    // For now, we'll apply the sandbox policy in a pre_exec hook
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.pre_exec(move || {
            apply_sandbox_policy_to_current_thread(&policy_clone, &cwd_clone)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
        });
    }
    
    cmd.spawn()
}

/// Apply sandbox policies inside this thread so only the child inherits
/// them, not the entire CLI process.
pub fn apply_sandbox_policy_to_current_thread(
    sandbox_policy: &SandboxPolicy,
    cwd: &Path,
) -> Result<()> {
    if !sandbox_policy.has_full_network_access() {
        install_network_seccomp_filter_on_current_thread()?;
    }

    if !sandbox_policy.has_full_disk_write_access() {
        let writable_roots = sandbox_policy
            .get_writable_roots_with_cwd(cwd)
            .into_iter()
            .map(|writable_root| writable_root.root)
            .collect();
        install_filesystem_landlock_rules_on_current_thread(writable_roots)?;
    }

    Ok(())
}

/// Installs Landlock file-system rules on the current thread allowing read
/// access to the entire file-system while restricting write access to
/// `/dev/null` and the provided list of `writable_roots`.
fn install_filesystem_landlock_rules_on_current_thread(writable_roots: Vec<PathBuf>) -> Result<()> {
    let abi = landlock::ABI::V5;
    let access_rw = landlock::AccessFs::from_all(abi);
    let access_ro = landlock::AccessFs::from_read(abi);

    let mut ruleset = landlock::Ruleset::default()
        .set_compatibility(landlock::CompatLevel::BestEffort)
        .handle_access(access_rw)?
        .create()?
        .add_rules(landlock::path_beneath_rules(&["/"], access_ro))?
        .add_rules(landlock::path_beneath_rules(&["/dev/null"], access_rw))?
        .set_no_new_privs(true);

    if !writable_roots.is_empty() {
        ruleset = ruleset.add_rules(landlock::path_beneath_rules(&writable_roots, access_rw))?;
    }

    let status = ruleset.restrict_self()?;

    if status.ruleset == landlock::RulesetStatus::NotEnforced {
        return Err(SandboxError::LandlockRestrict);
    }

    Ok(())
}

/// Installs a seccomp filter that blocks outbound network access except for
/// AF_UNIX domain sockets.
fn install_network_seccomp_filter_on_current_thread() -> Result<()> {
    // Build rule map.
    let mut rules: BTreeMap<i64, Vec<seccompiler::SeccompRule>> = BTreeMap::new();

    // Helper – insert unconditional deny rule for syscall number.
    let mut deny_syscall = |nr: i64| {
        rules.insert(nr, vec![]); // empty rule vec = unconditional match
    };

    deny_syscall(libc::SYS_connect);
    deny_syscall(libc::SYS_accept);
    deny_syscall(libc::SYS_accept4);
    deny_syscall(libc::SYS_bind);
    deny_syscall(libc::SYS_listen);
    deny_syscall(libc::SYS_getpeername);
    deny_syscall(libc::SYS_getsockname);
    deny_syscall(libc::SYS_shutdown);
    deny_syscall(libc::SYS_sendto);
    deny_syscall(libc::SYS_sendmsg);
    deny_syscall(libc::SYS_sendmmsg);
    deny_syscall(libc::SYS_recvmsg);
    deny_syscall(libc::SYS_recvmmsg);
    deny_syscall(libc::SYS_getsockopt);
    deny_syscall(libc::SYS_setsockopt);
    deny_syscall(libc::SYS_ptrace);

    // For `socket` we allow AF_UNIX (arg0 == AF_UNIX) and deny everything else.
    let unix_only_rule = seccompiler::SeccompRule::new(vec![seccompiler::SeccompCondition::new(
        0, // first argument (domain)
        seccompiler::SeccompCmpArgLen::Dword,
        seccompiler::SeccompCmpOp::Ne,
        libc::AF_UNIX as u64,
    )?])?;

    rules.insert(libc::SYS_socket, vec![unix_only_rule.clone()]);
    rules.insert(libc::SYS_socketpair, vec![unix_only_rule]);

    let filter = seccompiler::SeccompFilter::new(
        rules,
        seccompiler::SeccompAction::Allow,                     // default – allow
        seccompiler::SeccompAction::Errno(libc::EPERM as u32), // when rule matches – return EPERM
        if cfg!(target_arch = "x86_64") {
            seccompiler::TargetArch::x86_64
        } else if cfg!(target_arch = "aarch64") {
            seccompiler::TargetArch::aarch64
        } else {
            return Err(SandboxError::Io(std::io::Error::new(
                std::io::ErrorKind::Unsupported,
                "Unsupported architecture for seccomp filter"
            )));
        },
    )?;

    let prog: seccompiler::BpfProgram = filter.try_into()?;

    seccompiler::apply_filter(&prog)?;

    Ok(())
}
