//! The programs of a project whose work is turned down run at a low priority (decision 0048, *Quiet*): those running
//! as it is turned down, and each begun while it is, with whatever they start. On Linux and macOS each program and
//! its group are given the priority the press said; Windows is not asked, and says nothing of it.
//!
//! Back on, a program lowered stays so until it ends: the system raises no program's priority again without leave
//! that the daemon does not have. What is begun after is at the usual priority.

use std::collections::HashMap;
use std::sync::Mutex;

use kernel::spent::Owner;

use crate::Hosting;

/// The projects whose work is turned down, each with the priority its programs are given.
#[derive(Default)]
pub(crate) struct Turned(Mutex<HashMap<String, i32>>);

impl Hosting {
    /// `project`'s work turned down, its programs to run at `nice`; or back on, with none.
    pub(crate) fn turned_down(&self, project: &str, nice: Option<i32>) {
        let mut turned = self.inner.turned.0.lock().expect("hosting lock");
        let Some(nice) = nice else {
            turned.remove(project);
            return;
        };
        turned.insert(project.to_string(), nice);
        drop(turned);
        let services =
            self.services().into_iter().filter(|service| service.project.as_deref() == Some(project));
        let mut programs: Vec<u32> = services.map(|service| service.pid).filter(|pid| *pid > 0).collect();
        programs.extend(self.owned_by(project));
        for pid in programs {
            lower(pid, nice);
        }
    }

    /// Lowers the program numbered `pid`, begun for `owner`, where its project's work is turned down.
    pub(crate) fn lowered_if_turned_down(&self, pid: u32, owner: &Owner) {
        let Some(project) = owner.project.as_deref() else { return };
        let nice = self.inner.turned.0.lock().expect("hosting lock").get(project).copied();
        if let Some(nice) = nice {
            lower(pid, nice);
        }
    }
}

/// Gives the program numbered `pid`, and the group it leads, the priority `nice`.
#[cfg(unix)]
fn lower(pid: u32, nice: i32) {
    let Some(pid) = i32::try_from(pid).ok().and_then(rustix::process::Pid::from_raw) else { return };
    // Only ever lower: one that runs lower already is left so. A program that leads no group of its own is lowered
    // alone; either may be gone already, which is no fault.
    if rustix::process::getpriority_process(Some(pid)).is_ok_and(|now| now >= nice) {
        return;
    }
    let _ = rustix::process::setpriority_pgrp(Some(pid), nice);
    let _ = rustix::process::setpriority_process(Some(pid), nice);
}

#[cfg(not(unix))]
fn lower(_pid: u32, _nice: i32) {}
