//! Embedded EasyTier (`easytier-core.exe` + `wintun.dll`) lifecycle manager.
//! Extracts binaries on demand when enabled in Settings and runs `easytier-core`
//! in a hidden child process bound to a kill-on-close Windows Job Object.

use std::{
    fs,
    os::windows::{io::AsRawHandle, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

use anyhow::{Context, Result};
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
    },
};
use windows::core::PCWSTR;

use crate::log;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const EASYTIER_CORE_EXE: &[u8] = include_bytes!("../../../vendor/easytier/easytier-core.exe");
const WINTUN_DLL: &[u8] = include_bytes!("../../../vendor/easytier/wintun.dll");

pub const DEFAULT_NETWORK: &str = "desync-p2p";
pub const DEFAULT_SECRET: &str = "desync2026";
pub const DEFAULT_PEERS: &str = "tcp://183.230.36.171:11010,tcp://easytier.weiai.org.cn:11010";

#[derive(Clone, Debug, PartialEq, Eq)]
struct ActiveConfig {
    network: String,
    secret: String,
    peers: Vec<String>,
}

pub struct EasyTierManager {
    dir: PathBuf,
    child: Option<Child>,
    job: Option<HANDLE>,
    active: Option<ActiveConfig>,
}

// `HANDLE` wraps a raw Win32 kernel handle (`*mut c_void`) owned solely by `EasyTierManager`.
unsafe impl Send for EasyTierManager {}

impl EasyTierManager {
    pub fn new(base_dir: &Path) -> Self {
        Self {
            dir: base_dir.join("easytier"),
            child: None,
            job: None,
            active: None,
        }
    }

    /// Synchronizes the background `easytier-core.exe` process with current settings.
    pub fn sync(&mut self, enabled: bool, network: &str, secret: &str, peers: &str) {
        if !enabled {
            self.stop();
            return;
        }
        let cfg = ActiveConfig {
            network: normalize_or_default(network, DEFAULT_NETWORK),
            secret: normalize_or_default(secret, DEFAULT_SECRET),
            peers: parse_peers(peers),
        };
        let running = self
            .child
            .as_mut()
            .is_some_and(|c| matches!(c.try_wait(), Ok(None)));
        if running && self.active.as_ref() == Some(&cfg) {
            return;
        }
        self.stop();
        match self.start(&cfg) {
            Ok(()) => {
                log!(
                    "easytier: started network={} peers={}",
                    cfg.network,
                    cfg.peers.join(",")
                );
                self.active = Some(cfg);
            }
            Err(e) => {
                log!("easytier: failed to start: {e:#}");
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
            log!("easytier: stopped");
        }
        if let Some(job) = self.job.take() {
            unsafe {
                let _ = CloseHandle(job);
            }
        }
        self.active = None;
    }

    fn start(&mut self, cfg: &ActiveConfig) -> Result<()> {
        fs::create_dir_all(&self.dir).context("create easytier dir")?;
        let exe_path = self.dir.join("easytier-core.exe");
        let dll_path = self.dir.join("wintun.dll");
        ensure_file(&exe_path, EASYTIER_CORE_EXE)?;
        ensure_file(&dll_path, WINTUN_DLL)?;

        let mut cmd = Command::new(&exe_path);
        cmd.current_dir(&self.dir)
            .arg("--dhcp")
            .arg("--network-name")
            .arg(&cfg.network)
            .arg("--network-secret")
            .arg(&cfg.secret);
        for peer in &cfg.peers {
            cmd.arg("-p").arg(peer);
        }
        cmd.stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);

        let child = cmd.spawn().context("spawn easytier-core.exe")?;
        let job = create_kill_on_close_job(&child)?;
        self.child = Some(child);
        self.job = Some(job);
        Ok(())
    }
}

impl Drop for EasyTierManager {
    fn drop(&mut self) {
        self.stop();
    }
}

fn ensure_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let up_to_date = fs::metadata(path)
        .map(|m| m.len() == bytes.len() as u64)
        .unwrap_or(false);
    if !up_to_date {
        fs::write(path, bytes).with_context(|| format!("write {}", path.display()))?;
    }
    Ok(())
}

fn create_kill_on_close_job(child: &Child) -> Result<HANDLE> {
    unsafe {
        let job = CreateJobObjectW(None, PCWSTR::null()).context("CreateJobObjectW")?;
        let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if let Err(e) = SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            (&raw const info).cast(),
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        ) {
            let _ = CloseHandle(job);
            return Err(e).context("SetInformationJobObject");
        }
        let proc_handle = HANDLE(child.as_raw_handle());
        if let Err(e) = AssignProcessToJobObject(job, proc_handle) {
            let _ = CloseHandle(job);
            return Err(e).context("AssignProcessToJobObject");
        }
        Ok(job)
    }
}

pub fn normalize_or_default(value: &str, default: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        default.to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn parse_peers(raw: &str) -> Vec<String> {
    let list: Vec<String> = raw
        .split([',', ';', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect();
    if list.is_empty() {
        vec![DEFAULT_PEERS.to_string()]
    } else {
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_peers_handles_empty_and_multiple() {
        assert_eq!(parse_peers(""), vec![DEFAULT_PEERS]);
        assert_eq!(
            parse_peers("tcp://a:11010, udp://b:11010 ; tcp://c:11010"),
            vec!["tcp://a:11010", "udp://b:11010", "tcp://c:11010"]
        );
    }

    #[test]
    fn normalize_uses_default_when_blank() {
        assert_eq!(normalize_or_default("   ", DEFAULT_NETWORK), DEFAULT_NETWORK);
        assert_eq!(normalize_or_default(" my-net ", DEFAULT_NETWORK), "my-net");
    }
}
