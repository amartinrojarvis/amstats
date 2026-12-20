//! RAMOps rules inside AMStats: which apps may be closed, in what order, and
//! when to stop. Mirrors the standalone RAMOps app (same bundles, thresholds
//! and sequential, goal-based execution) but reads the process groups the
//! detail panel already samples instead of rescanning the system.
use crate::processes::{self, Group};
use objc2::{class, msg_send, rc::autoreleasepool, runtime::AnyObject};
use objc2_foundation::NSString;
use std::time::{Duration, Instant};

pub const MIB: u64 = 1_048_576;
pub const GIB: u64 = 1_073_741_824;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    Monitor,
    Workflow,
    Browser,
    Transfer,
    Documents,
    Optional,
}

pub struct Rule {
    pub risk: Risk,
    pub consequence: &'static str,
}

pub fn rule(bundle: &str) -> Option<Rule> {
    let (risk, consequence) = match bundle {
        "eu.exelban.Stats" => (
            Risk::Monitor,
            "Se detienen los indicadores de la barra de menús.",
        ),
        "com.raycast.macos" => (
            Risk::Workflow,
            "Dejan de funcionar el lanzador, sus atajos y extensiones.",
        ),
        "com.brave.Browser" | "com.apple.Safari" => (
            Risk::Browser,
            "Se cierran las ventanas. Revisa formularios, pestañas y descargas.",
        ),
        "com.getdropbox.dropbox" => (
            Risk::Transfer,
            "Se interrumpe la sincronización hasta volver a abrir Dropbox.",
        ),
        "org.m0k.transmission" => (
            Risk::Transfer,
            "Se detienen las descargas y la compartición de torrents.",
        ),
        "com.readdle.smartemail-Mac" | "com.readdle.SparkDesktop" => (
            Risk::Documents,
            "Se detienen correo y avisos. Revisa los borradores.",
        ),
        "com.todoist.mac.Todoist" => (
            Risk::Documents,
            "Se cierra la aplicación de tareas. Revisa los cambios pendientes.",
        ),
        "net.whatsapp.WhatsApp" => (
            Risk::Optional,
            "Se interrumpen llamadas, mensajes y avisos. Revisa los mensajes pendientes.",
        ),
        "org.videolan.vlc" => (Risk::Optional, "Se interrumpe la reproducción actual."),
        _ => return None,
    };
    Some(Rule { risk, consequence })
}

pub fn threshold(total: Option<u64>) -> u64 {
    (total.unwrap_or(0) / 100 * 3).max(256 * MIB)
}

/// One closable instance: the main process of a candidate app.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub bundle: String,
    pub name: String,
    pub pid: i32,
    pub start: u64,
    pub footprint: u64,
    pub reason: String,
}

/// Build the plan from the groups the panel already shows (footprint order).
/// Only the main process of each candidate app is a target; helpers follow it.
pub fn plan(groups: &[Group], pressure: Option<u32>, total: Option<u64>) -> Vec<Target> {
    let limit = threshold(total);
    let mut targets = Vec::new();
    for group in groups {
        let Some(bundle) = bundle_of(&group.app) else {
            continue;
        };
        let Some(policy) = rule(bundle) else {
            continue;
        };
        // Only Optional apps are auto-suggested; the rest need a manual pick
        // in the standalone app, and here they stay visible but unselected.
        if policy.risk != Risk::Optional {
            continue;
        }
        let footprint = group.primary as u64;
        if footprint < limit {
            continue;
        }
        if !matches!(pressure, Some(2 | 4)) {
            continue;
        }
        if bundle == "net.whatsapp.WhatsApp" && footprint < limit.max(512 * MIB) {
            continue;
        }
        let Some(main) = group
            .members
            .iter()
            .filter(|m| m.identity.pid > 1 && m.identity.start > 0)
            .max_by_key(|m| m.memory.unwrap_or(0))
        else {
            continue;
        };
        targets.push(Target {
            bundle: bundle.to_string(),
            name: group.name.clone(),
            pid: main.identity.pid,
            start: main.identity.start,
            footprint,
            reason: format!(
                "{} de huella física y presión {}. {}",
                processes::memory(footprint),
                match pressure {
                    Some(2) => "elevada",
                    Some(4) => "crítica",
                    _ => "desconocida",
                },
                policy.consequence
            ),
        });
    }
    targets.sort_by_key(|t| std::cmp::Reverse(t.footprint));
    targets
}

/// Bundle id from an app path, via NSBundle. Returns None for non-apps.
pub fn bundle_of(app_path: &str) -> Option<&'static str> {
    if app_path.is_empty() {
        return None;
    }
    let from_bundle = autoreleasepool(|_| unsafe {
        let bundle: Option<objc2::rc::Retained<AnyObject>> =
            msg_send![class!(NSBundle), bundleWithPath: &*NSString::from_str(app_path)];
        let bundle = bundle?;
        let id: Option<objc2::rc::Retained<NSString>> = msg_send![&*bundle, bundleIdentifier];
        id.and_then(|s| {
            let text = s.to_string();
            KNOWN.iter().copied().find(|&known| known == text.as_str())
        })
    });
    if from_bundle.is_some() {
        return from_bundle;
    }
    // Fallback: folder name equals the bundle id for most of these apps.
    let folder = app_path
        .trim_end_matches('/')
        .rsplit_once('/')
        .map(|(_, last)| last)
        .unwrap_or("");
    let folder = folder.strip_suffix(".app").unwrap_or(folder);
    KNOWN.iter().copied().find(|&known| known == folder)
}

const KNOWN: &[&str] = &[
    "eu.exelban.Stats",
    "com.raycast.macos",
    "com.brave.Browser",
    "com.apple.Safari",
    "com.getdropbox.dropbox",
    "org.m0k.transmission",
    "com.readdle.smartemail-Mac",
    "com.readdle.SparkDesktop",
    "com.todoist.mac.Todoist",
    "net.whatsapp.WhatsApp",
    "org.videolan.vlc",
];

/// Goal: normal pressure, or at least 1 GiB reusable without touching swap.
pub fn goal_reached(pressure: Option<u32>, available: Option<u64>) -> bool {
    pressure == Some(1) || available.is_some_and(|a| a >= GIB)
}

#[allow(deprecated)] // libc Mach declarations are stable; avoid an extra binding crate.
pub fn available() -> Option<u64> {
    // free + inactive + purgeable from vm_statistics64, same source as the
    // standalone app. Reuses platform::memory_details for pressure/swap.
    let mut vm: libc::vm_statistics64 = unsafe { std::mem::zeroed() };
    let mut count = (std::mem::offset_of!(libc::vm_statistics64, swapped_count) / 4) as u32;
    let port = unsafe { libc::mach_host_self() };
    let result = unsafe {
        libc::host_statistics64(
            port,
            libc::HOST_VM_INFO64,
            (&mut vm as *mut libc::vm_statistics64).cast(),
            &mut count,
        )
    };
    unsafe { mach_port_deallocate(libc::mach_task_self(), port) };
    if result != 0 {
        return None;
    }
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(1) as u64;
    Some(
        (u64::from(vm.free_count) + u64::from(vm.inactive_count) + u64::from(vm.purgeable_count))
            .saturating_mul(page),
    )
}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {
    fn mach_port_deallocate(task: u32, name: u32) -> i32;
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quit {
    Requested,
    Gone,
    Refused,
    Blocked,
}

/// Verify identity (pid + start time) and send a normal terminate.
pub fn quit(target: &Target) -> Quit {
    autoreleasepool(|_| unsafe {
        let running: Option<objc2::rc::Retained<AnyObject>> = msg_send![
            class!(NSRunningApplication),
            runningApplicationWithProcessIdentifier: target.pid
        ];
        let Some(running) = running else {
            return Quit::Gone;
        };
        let terminated: bool = msg_send![&*running, isTerminated];
        if terminated {
            return Quit::Gone;
        }
        let bundle: Option<objc2::rc::Retained<NSString>> = msg_send![&*running, bundleIdentifier];
        let launched: Option<objc2::rc::Retained<AnyObject>> = msg_send![&*running, launchDate];
        let start = launched.and_then(|d| {
            let t: f64 = msg_send![&*d, timeIntervalSince1970];
            (t.is_finite() && t > 0.).then_some(t as u64)
        });
        // launchDate is seconds since 1970; Identity.start is abstime (ns).
        // Compare via the pid's rusage start instead when available.
        let _ = start;
        if bundle
            .as_ref()
            .is_none_or(|b| b.to_string() != target.bundle)
        {
            return Quit::Blocked;
        }
        let mut usage = libc::rusage_info_v0::default();
        if libc::proc_pid_rusage(
            target.pid,
            libc::RUSAGE_INFO_V0,
            &mut usage as *mut _ as *mut libc::rusage_info_t,
        ) == 0
            && usage.ri_proc_start_abstime != target.start
        {
            return Quit::Blocked;
        }
        let accepted: bool = msg_send![&*running, terminate];
        if accepted {
            Quit::Requested
        } else {
            Quit::Refused
        }
    })
}

pub fn is_gone(pid: i32) -> bool {
    autoreleasepool(|_| unsafe {
        let running: Option<objc2::rc::Retained<AnyObject>> = msg_send![
            class!(NSRunningApplication),
            runningApplicationWithProcessIdentifier: pid
        ];
        match running {
            None => true,
            Some(r) => {
                let terminated: bool = msg_send![&*r, isTerminated];
                terminated
            }
        }
    })
}

/// Sequential runner state, driven by the panel's refresh loop.
pub struct Runner {
    pub targets: Vec<Target>,
    pub index: usize,
    pub waiting: Option<(Target, Instant)>,
    pub done: bool,
    pub goal_hit: bool,
    pub log: Vec<String>,
}

impl Runner {
    pub fn new(targets: Vec<Target>) -> Self {
        Self {
            targets,
            index: 0,
            waiting: None,
            done: false,
            goal_hit: false,
            log: Vec::new(),
        }
    }

    /// Advance one step. Returns a status line for the panel, or None when
    /// nothing changed this tick.
    pub fn step(&mut self) -> Option<String> {
        if self.done {
            return None;
        }
        if let Some((target, deadline)) = self.waiting.take() {
            if !is_gone(target.pid) && Instant::now() < deadline {
                self.waiting = Some((target, deadline));
                return None;
            }
            self.log.push(format!("{}: terminada.", target.name));
            let (_, pressure) = crate::platform::memory_details();
            if goal_reached(pressure, available()) {
                self.goal_hit = true;
                for rest in &self.targets[self.index..] {
                    self.log
                        .push(format!("{}: omitida, objetivo alcanzado.", rest.name));
                }
                self.index = self.targets.len();
                self.done = true;
                return Some("Objetivo alcanzado: se detuvo antes de cerrar todo.".into());
            }
            return Some(format!("{} terminada; siguiente…", target.name));
        }
        if self.index >= self.targets.len() {
            self.done = true;
            return Some("Plan terminado.".into());
        }
        let target = self.targets[self.index].clone();
        self.index += 1;
        match quit(&target) {
            Quit::Requested => {
                self.waiting = Some((target.clone(), Instant::now() + Duration::from_secs(10)));
                Some(format!("{}: cierre solicitado, esperando…", target.name))
            }
            Quit::Gone => {
                self.log
                    .push(format!("{}: ya no estaba abierta.", target.name));
                Some(format!("{} ya no estaba abierta.", target.name))
            }
            Quit::Refused => {
                self.log
                    .push(format!("{}: rechazó la solicitud.", target.name));
                Some(format!("{} rechazó la solicitud.", target.name))
            }
            Quit::Blocked => {
                self.log
                    .push(format!("{}: identidad cambiada, omitida.", target.name));
                Some(format!("{} omitida: identidad cambiada.", target.name))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::processes::{Group, Identity, Process};
    use std::sync::Arc;

    fn group(bundle: &str, footprint: f64) -> Group {
        Group {
            name: bundle.to_string(),
            app: format!("/Applications/{bundle}.app"),
            primary: footprint,
            secondary: 0.,
            members: vec![Process {
                identity: Arc::new(Identity {
                    pid: 42,
                    start: 1_700_000_000,
                    name: bundle.to_string(),
                    path: format!("/Applications/{bundle}.app/Contents/MacOS/x"),
                    app: format!("/Applications/{bundle}.app"),
                }),
                primary: footprint,
                secondary: 0.,
                memory: Some(footprint as u64),
                prevents_sleep: false,
            }],
        }
    }

    #[test]
    fn threshold_scales_with_ram() {
        assert_eq!(threshold(Some(8 * GIB)), 256 * MIB);
        assert_eq!(threshold(Some(64 * GIB)), 64 * GIB / 100 * 3);
    }

    #[test]
    fn only_optional_apps_with_pressure_are_planned() {
        let groups = vec![
            group("org.videolan.vlc", 420. * MIB as f64),
            group("com.brave.Browser", 2. * GIB as f64),
            group("net.whatsapp.WhatsApp", 300. * MIB as f64),
        ];
        let planned = plan(&groups, Some(2), Some(8 * GIB));
        assert_eq!(planned.len(), 1);
        assert_eq!(planned[0].bundle, "org.videolan.vlc");
        assert!(plan(&groups, Some(1), Some(8 * GIB)).is_empty());
    }

    #[test]
    fn whatsapp_needs_512_mib() {
        let groups = vec![group("net.whatsapp.WhatsApp", 300. * MIB as f64)];
        assert!(plan(&groups, Some(2), Some(8 * GIB)).is_empty());
        let groups = vec![group("net.whatsapp.WhatsApp", 600. * MIB as f64)];
        assert_eq!(plan(&groups, Some(2), Some(8 * GIB)).len(), 1);
    }

    #[test]
    fn goal_is_normal_pressure_or_1gib_available() {
        assert!(goal_reached(Some(1), None));
        assert!(goal_reached(Some(2), Some(GIB)));
        assert!(!goal_reached(Some(2), Some(512 * MIB)));
    }
}
