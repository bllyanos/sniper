use procfs::net::{tcp, tcp6, udp, udp6, TcpState};
use procfs::process::{all_processes, FDTarget};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Protocol {
    Tcp,
    Udp,
}

impl std::fmt::Display for Protocol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Protocol::Tcp => write!(f, "TCP"),
            Protocol::Udp => write!(f, "UDP"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: i32,
    pub name: String,
    pub port: u16,
    pub protocol: Protocol,
    pub state: String,
}

pub fn is_root() -> bool {
    #[cfg(unix)]
    {
        unsafe { libc::getuid() == 0 }
    }
    #[cfg(not(unix))]
    {
        false
    }
}

pub fn get_listening_processes() -> color_eyre::Result<Vec<ProcessInfo>> {
    let all_procs = all_processes()?;
    let mut inode_to_process: HashMap<u64, (i32, String)> = HashMap::new();

    for p in all_procs {
        if let Ok(process) = p {
            let pid = process.pid;
            let comm = if let Ok(cmdline) = process.cmdline() {
                if !cmdline.is_empty() {
                    // Try to get the first argument (executable name)
                    // or just the first item in the list
                    std::path::Path::new(&cmdline[0])
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| cmdline[0].clone())
                } else {
                    process.stat().map(|s| s.comm).unwrap_or_else(|_| "Unknown".to_string())
                }
            } else {
                process.stat().map(|s| s.comm).unwrap_or_else(|_| "Unknown".to_string())
            };
            if let Ok(fds) = process.fd() {
                for fd in fds.flatten() {
                    if let FDTarget::Socket(inode) = fd.target {
                        inode_to_process.insert(inode, (pid, comm.clone()));
                    }
                }
            }
        }
    }

    let mut processes = Vec::new();

    // TCP
    if let Ok(tcp_entries) = tcp() {
        for entry in tcp_entries {
            if entry.state == TcpState::Listen {
                if let Some((pid, name)) = inode_to_process.get(&entry.inode) {
                    processes.push(ProcessInfo {
                        pid: *pid,
                        name: name.clone(),
                        port: entry.local_address.port(),
                        protocol: Protocol::Tcp,
                        state: format!("{:?}", entry.state),
                    });
                }
            }
        }
    }

    // TCP6
    if let Ok(tcp6_entries) = tcp6() {
        for entry in tcp6_entries {
            if entry.state == TcpState::Listen {
                if let Some((pid, name)) = inode_to_process.get(&entry.inode) {
                    processes.push(ProcessInfo {
                        pid: *pid,
                        name: name.clone(),
                        port: entry.local_address.port(),
                        protocol: Protocol::Tcp,
                        state: format!("{:?}", entry.state),
                    });
                }
            }
        }
    }

    // UDP
    if let Ok(udp_entries) = udp() {
        for entry in udp_entries {
            // UDP doesn't have states like TCP, but we can check if it's "bound"
            if let Some((pid, name)) = inode_to_process.get(&entry.inode) {
                processes.push(ProcessInfo {
                    pid: *pid,
                    name: name.clone(),
                    port: entry.local_address.port(),
                    protocol: Protocol::Udp,
                    state: "BOUND".to_string(),
                });
            }
        }
    }

    // UDP6
    if let Ok(udp6_entries) = udp6() {
        for entry in udp6_entries {
            if let Some((pid, name)) = inode_to_process.get(&entry.inode) {
                processes.push(ProcessInfo {
                    pid: *pid,
                    name: name.clone(),
                    port: entry.local_address.port(),
                    protocol: Protocol::Udp,
                    state: "BOUND".to_string(),
                });
            }
        }
    }

    // Deduplicate if multiple entries for same PID/Port/Protocol
    // (e.g. listening on both 0.0.0.0 and [::])
    processes.sort_by_key(|p| (p.port, p.pid, p.protocol.clone()));
    processes.dedup_by(|a, b| a.pid == b.pid && a.port == b.port && a.protocol == b.protocol);

    Ok(processes)
}