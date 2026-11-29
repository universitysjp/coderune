//! Background installation for the application-owned skill library.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use coderune_app::{install_skill_request, map_skill_error, SkillRequest};
use coderune_domain::{AppError, ErrorCode, InstalledSkill};
use rune::Tx;

pub(crate) struct SkillInstall {
    pub(crate) busy: bool,
    pending: Option<Receiver<Result<Vec<InstalledSkill>, AppError>>>,
}

impl SkillInstall {
    pub(crate) fn new() -> Self {
        Self {
            busy: false,
            pending: None,
        }
    }

    pub(crate) fn start(&mut self, request: SkillRequest, root: PathBuf) -> bool {
        if self.busy {
            return false;
        }
        let (sender, receiver) = mpsc::channel();
        let worker = std::thread::Builder::new()
            .name("coderune-skills".into())
            .spawn(move || {
                let result = install_skill_request(&request, &root)
                    .map(|report| report.installed)
                    .map_err(map_skill_error);
                let _ = sender.send(result);
            });
        match worker {
            Ok(_) => {
                self.pending = Some(receiver);
                self.busy = true;
                true
            }
            Err(_) => false,
        }
    }

    pub(crate) fn poll(&mut self, tx: &mut Tx) -> Option<Result<Vec<InstalledSkill>, AppError>> {
        let pending = self.pending.as_ref()?;
        match pending.try_recv() {
            Ok(result) => {
                self.pending = None;
                self.busy = false;
                Some(result)
            }
            Err(TryRecvError::Empty) => {
                tx.wake_after(Duration::from_millis(100));
                None
            }
            Err(TryRecvError::Disconnected) => {
                self.pending = None;
                self.busy = false;
                Some(Err(AppError::new(
                    ErrorCode::SkillInstallFailed,
                    "The skill installer ended unexpectedly.",
                )))
            }
        }
    }
}
