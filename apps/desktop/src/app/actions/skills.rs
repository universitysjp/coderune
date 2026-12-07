//! The application-owned skill library: install, removal, and agent use.

use coderune_app::{parse_skill_command, SkillRequest};
use coderune_domain::{AppError, ErrorCode};
use rune::{TextEdit, Tx};

use crate::app::{CoderuneApp, SubagentsTab};

impl CoderuneApp {
    pub(crate) fn select_subagents_tab(&mut self, tab: SubagentsTab) {
        self.subagents_tab = tab;
        self.error = None;
        self.notice = None;
    }

    pub(crate) fn install_skill_command(&mut self) {
        let command = self.skill_command.text.trim();
        if command.is_empty() {
            self.error = Some(AppError::new(
                ErrorCode::SkillSourceInvalid,
                "Paste a command such as `npx skills add owner/repo --skill name`.",
            ));
            self.notice = None;
            return;
        }
        match parse_skill_command(command) {
            Ok(request) => self.start_skill_install(request),
            Err(error) => {
                self.error = Some(coderune_app::map_skill_error(error));
                self.notice = None;
            }
        }
    }

    pub(crate) fn install_catalog_skill(&mut self, source: &str, skill: &str) {
        self.start_skill_install(SkillRequest::for_catalog(source, skill));
    }

    fn start_skill_install(&mut self, request: SkillRequest) {
        let Some(workspace) = self.workspace.as_ref() else {
            self.error = Some(AppError::new(
                ErrorCode::SkillInstallFailed,
                "Open a workspace before installing a skill.",
            ));
            self.notice = None;
            return;
        };
        let root = workspace.skills_root();
        if !self.skill_install.start(request, root) {
            self.error = Some(AppError::new(
                ErrorCode::SkillInstallFailed,
                "The skill installer is already running.",
            ));
            self.notice = None;
        } else {
            self.error = None;
            self.notice = None;
        }
    }

    /// Apply a finished background install. Returns whether this frame changed.
    pub(crate) fn poll_skill_install(&mut self, tx: &mut Tx) -> bool {
        let Some(result) = self.skill_install.poll(tx) else {
            return false;
        };
        let feedback = match result {
            Ok(skills) => {
                let names = skills
                    .iter()
                    .map(|skill| format!("{}/{}", skill.collection, skill.name))
                    .collect::<Vec<_>>()
                    .join(", ");
                let recorded = self
                    .workspace
                    .as_mut()
                    .ok_or_else(|| {
                        AppError::new(
                            ErrorCode::SkillInstallFailed,
                            "The workspace closed before the skill was saved.",
                        )
                    })
                    .and_then(|workspace| workspace.record_installed_skills(skills));
                recorded.map(|()| {
                    format!(
                        "Installed {names}. Skill files stay in Coderune's data folder, not the project."
                    )
                })
            }
            Err(error) => Err(error),
        };
        match feedback {
            Ok(message) => {
                self.notice = Some(message);
                self.error = None;
            }
            Err(error) => {
                self.error = Some(error);
                self.notice = None;
            }
        }
        self.skill_command = TextEdit::default();
        true
    }

    pub(crate) fn set_skill_agent(&mut self, id: &str, agent: &str, enabled: bool) {
        let Some(workspace) = self.workspace.as_mut() else {
            return;
        };
        if let Err(error) = workspace.set_skill_agent(id, agent, enabled) {
            self.error = Some(error);
            self.notice = None;
        } else {
            self.error = None;
        }
    }

    pub(crate) fn remove_skill(&mut self, id: &str) {
        let Some(workspace) = self.workspace.as_mut() else {
            return;
        };
        match workspace.remove_skill(id) {
            Ok(()) => {
                self.notice = Some("Skill removed from Coderune's skill library.".to_string());
                self.error = None;
            }
            Err(error) => {
                self.error = Some(error);
                self.notice = None;
            }
        }
    }

    pub(crate) fn skill_install_busy(&self) -> bool {
        self.skill_install.busy
    }
}
