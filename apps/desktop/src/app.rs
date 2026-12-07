//! Coderune's native desktop application.

pub(crate) mod actions;
pub(crate) mod root;
pub(crate) mod scenes;

pub(crate) use root::{on_key, poll, view};

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;

use coderune_app::{PreviewSession, Workspace};
use coderune_avatars::BotAvatarStage;
#[cfg(test)]
use coderune_domain::{AgentId, ExperienceStage};
use coderune_domain::{AppError, ContextCapture};
use rune::TextEdit;

use coderune_ui::icons;

use crate::agent_detection::AgentDetection;
use crate::chats::Chats;
use crate::forms::{DocumentForm, ProfileForm, ProjectForm};
use crate::preferences::Preferences;
use crate::shell::SidebarPane;
use crate::updates::Updates;
use actions::chats::{ChatCatalog, ChatMenu, ChatTurn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Home,
    Profile,
    Projects,
    Documents,
    Subagents,
    Capture,
    /// The avatar gallery: a development scene, reachable with `--scene avatars`.
    Avatars,
}

impl View {
    pub fn label(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Profile => "Profile",
            Self::Projects => "Projects",
            Self::Documents => "Documents",
            Self::Subagents => "Subagents",
            Self::Capture => "Capture",
            Self::Avatars => "Avatars",
        }
    }

    pub fn icon(self) -> &'static rune::Icon {
        match self {
            Self::Home => &icons::HOUSE,
            Self::Profile => &icons::USER,
            Self::Projects => &icons::FOLDER,
            Self::Documents => &icons::FILES,
            Self::Subagents => &icons::ROBOT,
            Self::Capture => &icons::SCAN,
            Self::Avatars => &icons::ROBOT,
        }
    }

    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Profile => "profile",
            Self::Projects => "projects",
            Self::Documents => "documents",
            Self::Subagents => "subagents",
            Self::Capture => "capture",
            Self::Avatars => "avatars",
        }
    }

    pub(crate) fn nav_key(self) -> &'static str {
        match self {
            Self::Home => "nav-home",
            Self::Profile => "nav-profile-footer",
            Self::Projects => "nav-projects",
            Self::Documents => "nav-documents",
            Self::Subagents => "nav-subagents",
            Self::Capture => "nav-capture",
            Self::Avatars => "nav-avatars",
        }
    }
}

/// The chat's side panel: what the conversation is grounded in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ChatPanel {
    #[default]
    Context,
    Documents,
}

impl ChatPanel {
    pub(crate) const ALL: [Self; 2] = [Self::Context, Self::Documents];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Context => "Context",
            Self::Documents => "Documents",
        }
    }

    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Context => "context",
            Self::Documents => "documents",
        }
    }
}

/// Subagents' two horizontal tabs: defined specialists and the application-owned skill library.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum SubagentsTab {
    #[default]
    Specialists,
    Skills,
}

impl SubagentsTab {
    pub(crate) const ALL: [Self; 2] = [Self::Specialists, Self::Skills];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Specialists => "Subagents",
            Self::Skills => "Skills",
        }
    }

    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Specialists => "specialists",
            Self::Skills => "skills",
        }
    }

    pub(crate) fn icon(self) -> &'static rune::Icon {
        match self {
            Self::Specialists => &icons::ROBOT,
            Self::Skills => &icons::CUBE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsSection {
    Preferences,
    Appearance,
    Notifications,
    Providers,
    Projects,
    Shortcuts,
}

impl SettingsSection {
    /// The rail's destinations, in order.
    pub(crate) const ALL: [Self; 6] = [
        Self::Preferences,
        Self::Appearance,
        Self::Notifications,
        Self::Providers,
        Self::Projects,
        Self::Shortcuts,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Preferences => "Preferences",
            Self::Appearance => "Appearance",
            Self::Notifications => "Notifications",
            Self::Providers => "Agents",
            Self::Projects => "Projects",
            Self::Shortcuts => "Shortcuts",
        }
    }

    /// The line under the page's title.
    pub(crate) fn description(self) -> &'static str {
        match self {
            Self::Preferences => "How Coderune behaves, and where it keeps your data.",
            Self::Appearance => "The colour scheme and the faces for text and code.",
            Self::Notifications => "What Coderune tells you while agents work.",
            Self::Providers => "The coding agents this app can run, and how they connect.",
            Self::Projects => "The folders Coderune keeps context and chats for.",
            Self::Shortcuts => "Every destination and window command, with its keys.",
        }
    }

    pub(crate) fn icon(self) -> &'static rune::Icon {
        match self {
            Self::Preferences => &icons::SLIDERS,
            Self::Appearance => &icons::APPEARANCE,
            Self::Notifications => &icons::NOTIFICATIONS,
            Self::Providers => &icons::PROVIDERS,
            Self::Projects => &icons::FOLDER,
            Self::Shortcuts => &icons::KEYBOARD_OUTLINE,
        }
    }

    /// The stable id Settings' rail, pages, and tests address it by.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Self::Preferences => "preferences",
            Self::Appearance => "appearance",
            Self::Notifications => "notifications",
            Self::Providers => "agents",
            Self::Projects => "projects",
            Self::Shortcuts => "shortcuts",
        }
    }
}

pub(crate) const VIEW_SHORTCUTS: [(char, View); 5] = [
    ('1', View::Home),
    ('2', View::Profile),
    ('3', View::Projects),
    ('4', View::Documents),
    ('5', View::Subagents),
];

/// Profile's two views: the required baseline and the optional details that
/// live inside the app after onboarding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileTab {
    Baseline,
    Details,
}

/// The optional profile sections. One open at a time keeps the details view
/// scannable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileSection {
    Skills,
    Education,
    Employment,
    Projects,
    Certifications,
    Links,
    Preferences,
}

impl ProfileSection {
    pub const ALL: [Self; 7] = [
        Self::Skills,
        Self::Education,
        Self::Employment,
        Self::Projects,
        Self::Certifications,
        Self::Links,
        Self::Preferences,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Skills => "Self-reported skills",
            Self::Education => "Education",
            Self::Employment => "Employment",
            Self::Projects => "Project experience",
            Self::Certifications => "Certifications",
            Self::Links => "Links",
            Self::Preferences => "Learning preferences",
        }
    }

    /// The stable id the profile rail and tests address a section by.
    pub fn id(self) -> &'static str {
        match self {
            Self::Skills => "skills",
            Self::Education => "education",
            Self::Employment => "employment",
            Self::Projects => "projects",
            Self::Certifications => "certifications",
            Self::Links => "links",
            Self::Preferences => "preferences",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Skills => "One skill per line: topic | beginner, intermediate, or advanced.",
            Self::Education => "One per line: institution | qualification | period | details.",
            Self::Employment => "One per line: employer | role | period | details.",
            Self::Projects => "One per line: name | role | period | details.",
            Self::Certifications => "One per line: name | issuer | year.",
            Self::Links => "One per line: label | https://example.com.",
            Self::Preferences => "How you like to learn, and any notes for later sessions.",
        }
    }
}

pub(crate) struct ContextItem {
    pub label: &'static str,
    pub done: bool,
}

pub struct CaptureDetail {
    pub capture: ContextCapture,
    pub contents: BTreeMap<String, String>,
    pub selected_path: Option<String>,
}

pub struct CoderuneApp {
    pub(crate) workspace: Option<Workspace>,
    pub(crate) fatal: Option<String>,
    pub(crate) view: View,
    pub(crate) sidebar: SidebarPane,
    /// Whether the onboarding dialog is showing. It can be dismissed into the
    /// Profile panel, which finishes the same baseline.
    pub(crate) onboarding_visible: bool,
    pub profile_tab: ProfileTab,
    pub profile_section: Option<ProfileSection>,
    pub(crate) profile_form: ProfileForm,
    pub(crate) project_form: ProjectForm,
    /// The new-project dialog opened by picking a folder.
    pub(crate) project_dialog: bool,
    pub(crate) project_scope_expanded: bool,
    pub(crate) document_form: DocumentForm,
    pub(crate) capture_session: Option<PreviewSession>,
    pub(crate) capture_reviewed: bool,
    pub(crate) captures: Vec<ContextCapture>,
    projects_with_captures: BTreeSet<String>,
    pub(crate) capture_detail: Option<CaptureDetail>,
    pub(crate) confirm_delete_project: Option<String>,
    pub(crate) confirm_delete_capture: Option<String>,
    pub(crate) confirm_delete_all: bool,
    /// The archived chat awaiting a permanent delete.
    pub(crate) confirm_delete_chat: Option<String>,
    pub(crate) settings: Option<SettingsSection>,
    pub(crate) subagents_tab: SubagentsTab,
    /// The chat's side panel: closed, or showing one of its tabs.
    pub(crate) chat_panel: Option<ChatPanel>,
    pub(crate) chat_panel_pane: rune_kit::shell::PaneState,
    pub(crate) chat_panel_grab: Option<rune_kit::shell::PaneState>,
    /// The font list open in Settings, by row.
    pub(crate) font_menu: Option<&'static str>,
    pub(crate) settings_feedback: Option<Result<String, AppError>>,
    preferences: Preferences,
    pub(crate) agent_detection: AgentDetection,
    pub(crate) updates: Updates,
    /// The pasted `npx skills add` command, and the install running off-thread.
    pub(crate) skill_command: TextEdit,
    pub(crate) skill_install: crate::skills::SkillInstall,
    /// Chats on disk and the tabs open in this window.
    pub(crate) chats: Chats,
    pub(crate) chat_draft: TextEdit,
    chat_drafts: HashMap<String, TextEdit>,
    pub(crate) chat_turns: HashMap<String, ChatTurn>,
    /// How many of each chat's newest messages the transcript shows.
    pub(crate) chat_visible: HashMap<String, usize>,
    pub(crate) chat_feedback: HashMap<String, String>,
    pub(crate) chat_catalog: ChatCatalog,
    pub(crate) chat_menu: Option<ChatMenu>,
    pub(crate) chat_model_menu: rune_kit::ComboboxState,
    /// The sidebar chat whose details card is showing.
    pub(crate) hovered_chat: Option<String>,
    /// The family lists last handed to the text system.
    applied_fonts: Option<(String, String)>,
    pub error: Option<AppError>,
    pub notice: Option<String>,
    /// The animated avatars on screen, keyed by subagent or gallery id.
    pub(crate) avatars: BotAvatarStage,
}

impl CoderuneApp {
    pub fn init() -> Self {
        let mut fatal = None;
        let mut workspace = match Workspace::open_default() {
            Ok(workspace) => Some(workspace),
            Err(error) => {
                fatal = Some(format!("Could not open local storage: {error}"));
                None
            }
        };
        let launch = std::env::args()
            .nth(1)
            .filter(|argument| !argument.starts_with("--"))
            .map(PathBuf::from);
        if let (Some(workspace), Some(directory)) = (workspace.as_mut(), launch) {
            if let Err(error) = workspace.adopt_launch_directory(directory) {
                fatal = Some(format!("Could not inspect the launch directory: {error}"));
            }
        }
        let profile_form = match workspace.as_ref() {
            Some(workspace) => ProfileForm::from_value(
                workspace.onboarding.profile.as_ref(),
                workspace.onboarding.draft.as_ref(),
            ),
            None => ProfileForm::from_value(None, None),
        };
        let project_form = match workspace
            .as_ref()
            .and_then(|workspace| workspace.selected_project())
        {
            Some(project) => ProjectForm::from_project(project),
            None => ProjectForm::empty(
                workspace
                    .as_ref()
                    .and_then(|workspace| workspace.launch_directory.clone()),
            ),
        };
        let preferences = workspace
            .as_ref()
            .map(|workspace| Preferences::load(&Preferences::path(&workspace.data_path())))
            .transpose()
            .unwrap_or_else(|error| {
                eprintln!("Could not load desktop settings: {error}");
                None
            })
            .unwrap_or_default();
        let mut chat_error = None;
        let chats = workspace.as_ref().map_or_else(Chats::default, |workspace| {
            let path = Chats::path(&workspace.data_path());
            Chats::load(&path).unwrap_or_else(|error| {
                chat_error = Some(AppError::new(
                    coderune_domain::ErrorCode::UnreadablePath,
                    format!("Could not load saved chats: {error}"),
                ));
                Chats::unreadable(path)
            })
        });
        let mut app = Self {
            workspace,
            fatal,
            view: View::Home,
            sidebar: SidebarPane::default(),
            onboarding_visible: true,
            profile_tab: ProfileTab::Baseline,
            profile_section: None,
            profile_form,
            project_form,
            project_dialog: false,
            project_scope_expanded: false,
            document_form: DocumentForm::empty(),
            capture_session: None,
            capture_reviewed: false,
            captures: Vec::new(),
            projects_with_captures: BTreeSet::new(),
            capture_detail: None,
            confirm_delete_project: None,
            confirm_delete_capture: None,
            confirm_delete_all: false,
            confirm_delete_chat: None,
            settings: None,
            subagents_tab: SubagentsTab::Specialists,
            chat_panel: None,
            chat_panel_pane: rune_kit::shell::PaneState::new(320.0).range(240.0, 420.0),
            chat_panel_grab: None,
            font_menu: None,
            settings_feedback: None,
            preferences,
            agent_detection: AgentDetection::default(),
            updates: Updates::new(),
            skill_command: TextEdit::default(),
            skill_install: crate::skills::SkillInstall::new(),
            chats,
            chat_draft: TextEdit::default(),
            chat_drafts: HashMap::new(),
            chat_turns: HashMap::new(),
            chat_visible: HashMap::new(),
            chat_feedback: HashMap::new(),
            chat_catalog: ChatCatalog::default(),
            chat_menu: None,
            chat_model_menu: rune_kit::ComboboxState::default(),
            hovered_chat: None,
            applied_fonts: None,
            error: chat_error,
            notice: None,
            avatars: BotAvatarStage::new(),
        };
        if let Some(workspace) = &app.workspace {
            match workspace.projects_with_captures() {
                Ok(projects) => app.projects_with_captures = projects,
                Err(error) => app.error = Some(error),
            }
        }
        app.refresh_captures();
        if app.active_chat().is_some() {
            app.refresh_chat_agents();
        }
        app
    }

    pub(crate) fn navigate(&mut self, view: View) {
        self.view = view;
        self.settings = None;
        self.font_menu = None;
        self.error = None;
        self.notice = None;
        self.confirm_delete_project = None;
        self.confirm_delete_capture = None;
        self.show_workspace();
    }
}

impl Drop for CoderuneApp {
    fn drop(&mut self) {
        self.finish_chat_turns();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent_detection::Check;
    use crate::app::scenes::{scene_chat, scene_home, scene_projects, seed_demo};
    use crate::forms::edit;
    use rune::{Env, Runtime};

    /// Tests that point the app at a temporary data folder must not overlap.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn onboarding_confirms_the_required_answers() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        assert!(state.onboarding_required());

        state.confirm_onboarding();
        assert!(state.onboarding_required());
        assert!(state.error.is_some());

        state.profile_form.display_name = edit("Ada");
        state.profile_form.stage = Some(ExperienceStage::EarlyCareer);
        state.confirm_onboarding();
        assert!(state.onboarding_required());
        assert!(state.error.is_some());

        state.profile_form.new_to_coding = true;
        state.profile_form.goals = edit("Learn Rust");
        state.confirm_onboarding();
        assert!(!state.onboarding_required());
        assert!(state.error.is_none());
    }

    #[test]
    fn the_profile_panel_finishes_onboarding_after_it_is_dismissed() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        state.dismiss_onboarding();
        assert!(!state.onboarding_visible);
        assert_eq!(state.view, View::Profile);

        state.profile_form.display_name = edit("Ada");
        state.profile_form.stage = Some(ExperienceStage::EarlyCareer);
        state.profile_form.new_to_coding = true;
        state.profile_form.goals = edit("Learn Rust");
        state.save_profile();
        assert!(!state.onboarding_required());
        assert!(state.error.is_none());
    }

    #[test]
    fn a_new_project_folder_opens_the_quick_questions() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        seed_demo(&mut state);
        let folder = tempfile::tempdir().unwrap();
        state.start_new_project(folder.path());
        assert!(state.project_dialog);
        assert!(state.project_form.editing.is_none());

        // A goal is the one thing the quick questions insist on.
        state.project_form.goals = edit("");
        state.create_project_from_dialog();
        assert!(state.project_dialog);
        assert!(state.error.is_some());

        state.project_form.goals = edit("Ship the desktop app");
        state.create_project_from_dialog();
        assert!(!state.project_dialog);
        assert!(state.project_form.editing.is_some());
        assert!(state.workspace.as_ref().unwrap().projects.len() >= 2);
    }

    #[test]
    fn chat_prompts_align_right_and_replies_render_markdown() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        scene_chat(&mut state);
        let mut app = Runtime::new(
            state,
            view,
            (1280.0, 860.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);

        let [prompt_x, ..] = app.presented("chat-message-0").unwrap().0;
        let [reply_x, ..] = app.presented("chat-message-1").unwrap().0;
        assert!(
            prompt_x > reply_x,
            "the developer prompt should sit right: prompt {prompt_x}, reply {reply_x}"
        );
        assert!(app.find("chat-message-1-markdown").is_some());
        assert!(app.find("chat-message-1-copy-0").is_some());
    }

    #[test]
    fn long_chats_open_at_the_latest_messages() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        scene_chat(&mut state);
        let chat = state.active_chat().unwrap().id.clone();
        for index in 0..88 {
            state.chats.add_message(
                &chat,
                crate::chats::Author::Coderune,
                &format!("Earlier message {index}"),
            );
        }
        let mut app = Runtime::new(
            state,
            view,
            (1280.0, 860.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);

        assert!(app.find("chat-message-0").is_none());
        assert!(app.find("chat-message-89").is_some());
        assert!(app.find("load-earlier-messages").is_some());

        app.update(|state, _| state.load_earlier_messages());
        app.update(|state, _| state.load_earlier_messages());
        app.frame(1.0 / 60.0);
        assert!(app.find("chat-message-0").is_some());
    }

    #[test]
    fn hovering_a_chat_shows_its_details_card() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        scene_chat(&mut state);
        let chat = state.active_chat().unwrap().id.clone();
        let mut app = Runtime::new(
            state,
            view,
            (1280.0, 860.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);
        let [x, y, w, h] = app.presented(&format!("chat-{chat}")).unwrap().0;
        app.pointer_move(x + w / 2.0, y + h / 2.0);
        app.frame(1.0 / 60.0);

        assert!(app.find(&format!("chat-card-{chat}-card")).is_some());
        assert!(app.find(&format!("archive-chat-{chat}")).is_some());
    }

    #[test]
    fn archiving_keeps_the_transcript_and_restoring_brings_it_back() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        scene_chat(&mut state);
        let chat = state.active_chat().unwrap().id.clone();

        state.archive_chat(&chat);

        assert!(state.chats.active.is_none());
        assert_eq!(state.chats.archived().next().unwrap().messages.len(), 2);
        state.unarchive_chat(&chat);
        assert!(state.chats.archived().next().is_none());
        assert_eq!(state.chats.chat(&chat).unwrap().messages.len(), 2);

        state.delete_chat(&chat);
        assert!(state.chats.chat(&chat).is_none());
    }

    #[test]
    fn onboarding_and_workspace_render_headlessly() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let env = Env {
            system_dark: false,
            scale: 1.0,
        };

        let mut onboarding = Runtime::new(CoderuneApp::init(), view, (1280.0, 860.0), env);
        onboarding.frame(0.0);
        assert!(onboarding.find("onboarding-dialog").is_some());
        assert!(onboarding.presented("onboarding-body").unwrap().0[3] > 200.0);
        assert!(onboarding.find("stage-chip-EarlyCareer").is_some());
        assert!(onboarding.find("onboarding-confirm").is_some());

        let mut workspace_state = CoderuneApp::init();
        seed_demo(&mut workspace_state);
        let mut workspace = Runtime::new(workspace_state, view, (1280.0, 860.0), env);
        workspace.frame(0.0);
        assert!(workspace.find("nav-subagents").is_some());
        assert!(workspace.find("nav-capture").is_none());
        assert!(workspace.find("sidebar-settings").is_some());
        assert!(workspace.find("sidebar-toggle").is_none());

        let project_id = workspace
            .state
            .workspace
            .as_ref()
            .unwrap()
            .selected_project_id
            .as_ref()
            .unwrap();
        let [x, y, w, h] = workspace
            .presented(&format!("project-{project_id}"))
            .unwrap()
            .0;
        workspace.pointer_down(x + w / 2.0, y + h / 2.0);
        workspace.pointer_up(x + w / 2.0, y + h / 2.0);
        workspace.frame(0.0);
        assert!(workspace.find("t-workspace").is_some());
        assert!(workspace.find("projects").is_some());
        assert!(workspace.find("t-projects").is_none());
        assert!(workspace.find("brand").is_none());

        let position = |runtime: &Runtime<CoderuneApp>, key| runtime.presented(key).unwrap().0;
        let [_, _, profile_w, profile_h] = position(&workspace, "nav-profile-footer");
        assert!(profile_w > 150.0);
        assert!(profile_h > 0.0);
        assert!(workspace.find("nav-data-footer").is_none());

        let [x, y, w, _] = position(&workspace, "sidebar-resize");
        workspace.pointer_down(x + w / 2.0, y + 20.0);
        workspace.pointer_move(10.0, y + 20.0);
        workspace.pointer_up(10.0, y + 20.0);
        workspace.frame(0.0);
        assert!(workspace.find("nav-projects").is_none());
        assert!(workspace.find("projects").is_some());

        let [x, y, w, _] = position(&workspace, "sidebar-resize");
        workspace.pointer_down(x + w / 2.0, y + 20.0);
        workspace.pointer_move(230.0, y + 20.0);
        workspace.pointer_up(230.0, y + 20.0);
        workspace.frame(0.0);
        assert!(workspace.find("nav-projects").is_some());

        workspace.set_viewport((1000.0, 720.0), 1.0);
        workspace.frame(0.0);
        workspace.frame(1.0 / 60.0);
        assert!(workspace.find("nav-projects").is_none());
        assert!(workspace.find("projects").is_some());
        assert!(workspace.find("t-workspace").is_some());

        let [x, y, w, _] = position(&workspace, "sidebar-resize");
        workspace.pointer_down(x + w / 2.0, y + 20.0);
        workspace.pointer_move(320.0, y + 20.0);
        workspace.pointer_up(320.0, y + 20.0);
        workspace.set_viewport((960.0, 640.0), 1.0);
        workspace.frame(0.0);
        assert_eq!(position(&workspace, "workspace-sidebar")[2], 296.0);

        workspace.set_viewport((1080.0, 860.0), 2.0);
        workspace.frame(0.0);
        workspace.frame(1.0 / 60.0);
        assert!(workspace.find("nav-projects").is_some());
        let wide_sidebar = position(&workspace, "workspace-sidebar")[2];

        workspace.set_viewport((1079.5, 860.0), 2.0);
        workspace.frame(0.0);
        workspace.frame(1.0 / 60.0);
        assert!(workspace.find("nav-projects").is_none());
        workspace.update(|state, _| state.sidebar.toggle());
        workspace.frame(0.0);
        assert!(workspace.find("nav-projects").is_some());

        workspace.set_viewport((1280.0, 860.0), 2.0);
        workspace.frame(0.0);
        workspace.frame(1.0 / 60.0);
        assert_eq!(position(&workspace, "workspace-sidebar")[2], wide_sidebar);
    }

    #[test]
    fn project_chat_has_native_controls_and_preserves_workspace_selection() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        seed_demo(&mut state);
        let first = state.project_form.editing.clone().unwrap();
        let other_folder = tempfile::tempdir().unwrap();
        state.project_form = ProjectForm::empty(Some(other_folder.path().to_path_buf()));
        state.project_form.name = edit("Second project");
        state.project_form.goals = edit("Keep its chat separate");
        state.save_project();
        let second = state.project_form.editing.clone().unwrap();
        state.load_project_form(&first);
        state.view = View::Projects;
        state.agent_detection.check = Check::Finished;
        state.new_chat(&second);
        let chat_id = state.active_chat().unwrap().id.clone();
        state.chat_draft = edit("Draft only for this chat");
        let mut app = Runtime::new(
            state,
            view,
            (960.0, 640.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);
        app.frame(1.0 / 60.0);
        assert!(app.find("agent-panel").is_none());
        assert!(app.find("chat-agent-trigger").is_some());
        assert!(app.find("send-message").is_some());
        assert!(app.find(&format!("t-{chat_id}")).is_some());

        app.update(|state, _| state.show_workspace());
        assert_eq!(
            app.state
                .workspace
                .as_ref()
                .unwrap()
                .selected_project_id
                .as_deref(),
            Some(first.as_str())
        );
        assert_eq!(
            app.state.project_form.editing.as_deref(),
            Some(first.as_str())
        );
        app.update(|state, _| state.open_chat(&chat_id));
        assert_eq!(app.state.chat_draft.text, "Draft only for this chat");
        app.update(|state, _| state.new_chat(&first));
        assert!(app.state.chat_draft.text.is_empty());
        app.update(|state, _| state.close_chat(&chat_id));
        assert!(app.state.chats.chat(&chat_id).is_some());
        assert!(!app.state.chats.open.contains(&chat_id));
        assert!(CoderuneApp::init().chats.chat(&chat_id).is_some());
    }

    #[cfg(unix)]
    #[test]
    fn native_chat_saves_agent_replies_and_resumes_after_reopening() {
        use std::os::unix::fs::PermissionsExt;
        use std::time::{Duration, Instant};

        use coderune_agents::{CliAgentId, CliAgentStatus};

        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let executable = dir.path().join("codex-fixture");
        std::fs::write(
            &executable,
            r#"#!/bin/sh
set -eu
IFS= read -r initialize
printf '%s\n' '{"id":1,"result":{}}'
IFS= read -r initialized
IFS= read -r request
case "$request" in
  *'"method":"model/list"'*)
    printf '%s\n' '{"id":2,"result":{"data":[{"model":"example","displayName":"Example","isDefault":true,"supportedReasoningEfforts":[{"reasoningEffort":"high"}]}]}}'
    exit 0
    ;;
  *'"method":"thread/start"'*) reply='First reply' ;;
  *'"method":"thread/resume"'*'"threadId":"saved-thread"'*) reply='Continued reply' ;;
  *) exit 1 ;;
esac
printf '%s\n' '{"id":2,"result":{"thread":{"id":"saved-thread"}}}'
IFS= read -r turn
case "$turn" in *'"effort":"high"'*'"model":"example"'*) ;; *) exit 1 ;; esac
printf '%s\n' '{"id":3,"result":{"turn":{"id":"turn"}}}'
printf '{"method":"item/agentMessage/delta","params":{"threadId":"saved-thread","turnId":"turn","itemId":"reply","delta":"%s"}}\n' "$reply"
printf '%s\n' '{"method":"turn/completed","params":{"threadId":"saved-thread","turn":{"id":"turn","status":"completed"}}}'
"#,
        )
        .unwrap();
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o700)).unwrap();
        let configure = |state: &mut CoderuneApp| {
            state.agent_detection.check = Check::Finished;
            state.agent_detection.results = vec![CliAgentStatus {
                id: CliAgentId::Codex,
                name: "Codex",
                command: "codex",
                install_url: "",
                executable: Some(executable.clone()),
            }];
        };
        let wait_for_reply = |state: &mut CoderuneApp| {
            assert!(state.chat_draft.text.is_empty());
            let deadline = Instant::now() + Duration::from_secs(5);
            while !state.chat_turns.is_empty() {
                assert!(Instant::now() < deadline, "Agent turn did not finish");
                poll(state, 0.0, &mut rune::Tx::default());
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(state.chat_feedback.is_empty(), "{:?}", state.chat_feedback);
        };

        let mut state = CoderuneApp::init();
        seed_demo(&mut state);
        configure(&mut state);
        let project = state.project_form.editing.clone().unwrap();
        state.new_chat(&project);
        state.set_chat_agent(CliAgentId::Codex);
        let deadline = Instant::now() + Duration::from_secs(5);
        while !matches!(
            state.chat_catalog.status,
            actions::chats::CatalogStatus::Ready(_)
        ) {
            assert!(Instant::now() < deadline, "Model catalog did not load");
            poll(&mut state, 0.0, &mut rune::Tx::default());
            std::thread::sleep(Duration::from_millis(5));
        }
        let mut app = Runtime::new(
            state,
            view,
            (960.0, 640.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);
        let click = |app: &mut Runtime<CoderuneApp>, key| {
            let [x, y, w, h] = app
                .presented(key)
                .unwrap_or_else(|| panic!("Missing {key}"))
                .0;
            app.pointer_down(x + w / 2.0, y + h / 2.0);
            app.pointer_up(x + w / 2.0, y + h / 2.0);
            for _ in 0..24 {
                app.frame(1.0 / 60.0);
            }
        };
        click(&mut app, "chat-model-trigger");
        click(&mut app, "chat-model-picker-option-model:example");
        click(&mut app, "chat-effort-trigger");
        click(&mut app, "option1");
        app.update(|state, _| state.chat_draft = edit("First prompt"));
        app.frame(1.0 / 60.0);
        click(&mut app, "send-message");
        wait_for_reply(&mut app.state);
        drop(app);

        let mut reopened = CoderuneApp::init();
        configure(&mut reopened);
        assert_eq!(
            reopened.active_chat().unwrap().messages[1].text,
            "First reply"
        );
        reopened.chat_draft = edit("Second prompt");
        reopened.send_chat_message();
        wait_for_reply(&mut reopened);
        let chat = reopened.active_chat().unwrap();
        let reply = chat.messages.last().unwrap();
        assert_eq!(reply.author, crate::chats::Author::Agent(CliAgentId::Codex));
        assert_eq!(reply.text, "Continued reply");
    }

    #[cfg(unix)]
    #[test]
    fn terminal_shortcut_opens_the_active_chats_project_folder() {
        use std::os::unix::fs::PermissionsExt;
        use std::time::{Duration, Instant};

        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        seed_demo(&mut state);
        let folder = tempfile::tempdir().unwrap();
        state.project_form = ProjectForm::empty(Some(folder.path().to_path_buf()));
        state.project_form.name = edit("Terminal project");
        state.project_form.goals = edit("Verify the launch folder");
        state.save_project();
        let project = state.project_form.editing.clone().unwrap();
        state.agent_detection.check = Check::Finished;
        state.new_chat(&project);

        let terminal = dir.path().join("terminal-fixture");
        std::fs::write(&terminal, "#!/bin/sh\npwd -P > \"$0.cwd\"\n").unwrap();
        std::fs::set_permissions(&terminal, std::fs::Permissions::from_mode(0o700)).unwrap();
        let original = std::env::var_os("TERMINAL");
        std::env::set_var("TERMINAL", &terminal);
        let handled = on_key(
            &mut state,
            &rune::KeyEvent {
                key: rune::Key::Command('j'),
                mods: rune::Mods::default(),
            },
            &mut rune::Tx::default(),
        );
        if let Some(original) = original {
            std::env::set_var("TERMINAL", original);
        } else {
            std::env::remove_var("TERMINAL");
        }
        assert!(handled);

        let result = terminal.with_extension("cwd");
        let deadline = Instant::now() + Duration::from_secs(2);
        loop {
            if let Ok(path) = std::fs::read_to_string(&result) {
                if !path.trim().is_empty() {
                    assert_eq!(
                        std::path::Path::new(path.trim()),
                        folder.path().canonicalize().unwrap()
                    );
                    break;
                }
            }
            assert!(Instant::now() < deadline, "The terminal did not open");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn settings_opens_over_the_current_page_and_groups_storage_actions() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        scene_projects(&mut state);
        let export_path = dir.path().join("export.json");
        // Tall enough for the whole Preferences page, so the delete confirmation's
        // controls stay hit-testable without scrolling.
        let mut app = Runtime::new(
            state,
            view,
            (1280.0, 1200.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);

        let click = |app: &mut Runtime<CoderuneApp>, key| {
            let [x, y, w, h] = app.presented(key).unwrap().0;
            app.pointer_down(x + w / 2.0, y + h / 2.0);
            app.pointer_up(x + w / 2.0, y + h / 2.0);
            for _ in 0..24 {
                app.frame(1.0 / 60.0);
            }
        };
        assert!(app.find("settings-shortcut").is_none());
        click(&mut app, "nav-home");
        click(&mut app, "home-settings");
        assert!(app.find("settings-nav-preferences").is_some());
        assert!(app.find("check-updates").is_some());
        assert!(app.find("settings-back").is_some());
        assert!(app.find("projects").is_none());
        assert!(!app.state.dark_mode());
        click(&mut app, "settings-nav-appearance");
        assert!(app.find("dark-mode").is_some());
        click(&mut app, "dark-mode");
        assert!(app.state.dark_mode());
        assert!(CoderuneApp::init().dark_mode());
        click(&mut app, "settings-nav-shortcuts");
        assert!(app.find("navigation-shortcuts").is_some());
        assert!(app.find("window-shortcuts").is_some());
        for (_, view) in VIEW_SHORTCUTS {
            assert!(app.find(view.label()).is_some());
        }

        click(&mut app, "settings-nav-preferences");
        for key in ["open-data-folder", "export-data", "delete-data"] {
            assert!(app.find(key).is_some(), "missing storage action {key}");
        }
        assert!(app.find("check-updates").is_some());

        click(&mut app, "export-data");
        for _ in 0..8 {
            app.frame(1.0 / 60.0);
        }
        app.resolve_file_dialog(Some(export_path.clone())).unwrap();
        for _ in 0..8 {
            app.frame(1.0 / 60.0);
        }
        let exported: serde_json::Value =
            serde_json::from_slice(&std::fs::read(export_path).unwrap()).unwrap();
        assert_eq!(exported["projects"][0]["name"], "Coderune");

        click(&mut app, "delete-data");
        assert!(app.find("cancel-delete-data").is_some());
        click(&mut app, "delete-data");
        assert!(app.find("confirm-delete-data").is_some());
        click(&mut app, "cancel-delete-data");
        assert!(app.find("cancel-delete-data").is_none());

        click(&mut app, "settings-back");
        assert!(app.find("settings-nav-preferences").is_none());
        assert!(app.find("home-page").is_some());

        click(&mut app, "nav-home");
        click(&mut app, "home-settings");
        click(&mut app, "delete-data");
        click(&mut app, "confirm-delete-data");
        assert!(app.find("settings-nav-preferences").is_none());
        assert!(app.find("stage-chip-EarlyCareer").is_some());
    }

    #[test]
    fn settings_opens_install_instructions_only_for_missing_clis() {
        use coderune_agents::{CliAgentId, CliAgentStatus};

        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        scene_home(&mut state);
        state.agent_detection.results = vec![
            CliAgentStatus {
                id: CliAgentId::Codex,
                name: "Codex",
                command: "codex",
                install_url: "https://learn.chatgpt.com/docs/codex/cli",
                executable: Some(PathBuf::from("/opt/homebrew/bin/codex")),
            },
            CliAgentStatus {
                id: CliAgentId::OpenCode,
                name: "OpenCode",
                command: "opencode",
                install_url: "https://opencode.ai/docs/",
                executable: None,
            },
        ];
        state.agent_detection.check = Check::Finished;
        state.document_form.agent = Some(AgentId::Codex);
        state.select_settings(SettingsSection::Providers);
        let mut app = Runtime::new(state, view, (960.0, 640.0), Env::new(false, 1.0));
        for _ in 0..24 {
            app.frame(1.0 / 60.0);
        }

        assert!(app.find("recheck-agents").is_some());
        assert!(app.find("install-codex").is_none());
        assert!(app.find("agent-switch-opencode").is_none());
        let [x, y, w, h] = app.presented("agent-switch-codex").unwrap().0;
        app.pointer_down(x + w / 2.0, y + h / 2.0);
        app.pointer_up(x + w / 2.0, y + h / 2.0);
        app.frame(1.0 / 60.0);
        assert!(!app.state.agent_enabled(CliAgentId::Codex));
        assert_eq!(app.state.document_form.agent, None);
        assert!(!CoderuneApp::init().agent_enabled(CliAgentId::Codex));

        let [x, y, w, h] = app.presented("install-opencode").unwrap().0;
        app.pointer_down(x + w / 2.0, y + h / 2.0);
        app.pointer_up(x + w / 2.0, y + h / 2.0);
        app.frame(1.0 / 60.0);
        assert_eq!(app.take_url_requests(), ["https://opencode.ai/docs/"]);
    }

    #[test]
    fn subagents_skills_tab_shows_the_installer_and_the_popular_directory() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        seed_demo(&mut state);
        state.navigate(View::Subagents);
        let mut app = Runtime::new(
            state,
            view,
            (1280.0, 1200.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);
        // Default Subagents tab shows visible specialists and hides developer onboarding.
        assert!(app.find("subagents-tab-specialists").is_some());
        assert!(app.find("subagents-tab-skills").is_some());
        assert!(app.find("subagent-context-engine").is_some());
        assert!(app.find("subagent-teacher").is_some());
        assert!(app.find("subagent-developer-onboarding").is_none());

        // Switching to the Skills tab shows the installer and curated catalog.
        let [x, y, w, h] = app.presented("subagents-tab-skills").unwrap().0;
        app.pointer_down(x + w / 2.0, y + h / 2.0);
        app.pointer_up(x + w / 2.0, y + h / 2.0);
        for _ in 0..8 {
            app.frame(1.0 / 60.0);
        }
        assert!(app.find("install-skill").is_some());
        assert!(app.find("open-skill-folder").is_some());
        assert!(app.find("skills-add-card").is_some());
        assert!(app.find("skills-installed-card").is_some());
        assert!(app.find("catalog-skill-mattpocock-tdd").is_some());
        assert!(app.find("catalog-install-mattpocock-tdd").is_some());
    }

    #[test]
    fn navigating_from_sidebar_leaves_settings() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        seed_demo(&mut state);
        state.select_settings(SettingsSection::Preferences);
        let mut app = Runtime::new(
            state,
            view,
            (1280.0, 860.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);
        assert!(app.state.settings.is_some());
        assert!(app.find("sidebar-settings").is_some());

        let [x, y, w, h] = app.presented("nav-subagents").unwrap().0;
        app.pointer_down(x + w / 2.0, y + h / 2.0);
        app.pointer_up(x + w / 2.0, y + h / 2.0);
        for _ in 0..8 {
            app.frame(1.0 / 60.0);
        }
        assert!(app.state.settings.is_none());
        assert_eq!(app.state.view, View::Subagents);
        assert!(app.find("subagents-page").is_some());
    }

    #[test]
    fn settings_is_a_view_and_the_top_bar_carries_navigation() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        seed_demo(&mut state);
        state.select_settings(SettingsSection::Appearance);
        let mut app = Runtime::new(
            state,
            view,
            (1280.0, 860.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);

        let click = |app: &mut Runtime<CoderuneApp>, key| {
            let [x, y, w, h] = app.presented(key).unwrap().0;
            app.pointer_down(x + w / 2.0, y + h / 2.0);
            app.pointer_up(x + w / 2.0, y + h / 2.0);
            for _ in 0..24 {
                app.frame(1.0 / 60.0);
            }
        };

        // Settings is a page beside the sidebar, not a dialog over the workspace.
        assert!(app.find("settings-nav-appearance").is_some());
        assert!(app.find("settings-back").is_some());
        assert!(app.find("dark-mode").is_some());
        assert!(app.find("workspace-sidebar").is_some());

        // Choosing the top bar layout in Preferences moves the destinations into the
        // title bar and drops the sidebar while the page stays open.
        click(&mut app, "settings-nav-preferences");
        click(&mut app, "navigation-mode-top-bar");
        assert_eq!(
            app.state.navigation_mode(),
            crate::preferences::NavigationMode::TopBar
        );
        assert!(app.find("top-nav-Home").is_some());
        assert!(app.find("top-nav-Settings").is_some());
        assert!(app.find("workspace-sidebar").is_none());

        // Escape leaves it for the page behind.
        let handled = on_key(
            &mut app.state,
            &rune::KeyEvent {
                key: rune::Key::Escape,
                mods: rune::Mods::default(),
            },
            &mut rune::Tx::default(),
        );
        assert!(handled);
        assert!(app.state.settings.is_none());
    }

    #[test]
    fn chat_panel_documents_includes_developer_cv_and_project_srs() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        crate::app::scenes::scene_chat_panel_documents(&mut state);
        if let Some(workspace) = state.workspace.as_mut() {
            workspace.documents.push(coderune_domain::ImportedDocument {
                id: "fixture-cv".into(),
                kind: coderune_domain::DocumentKind::Cv,
                project_id: None,
                name: "Developer CV".into(),
                source_path: None,
                sha256: String::new(),
                text: "Rust and TypeScript developer.".into(),
                text_bytes: 30,
                created_at: "2026-01-01T00:00:00Z".into(),
            });
        }
        let mut app = Runtime::new(
            state,
            view,
            (1280.0, 860.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);
        assert!(app.find("chat-panel-document-fixture-srs").is_some());
        assert!(app.find("chat-panel-document-fixture-cv").is_some());
    }

    #[test]
    fn profile_preferences_renders_formats_and_notes_as_siblings() {
        let _guard = ENV_LOCK.lock().unwrap();
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CODERUNE_DATA_DIR", dir.path());
        let mut state = CoderuneApp::init();
        seed_demo(&mut state);
        state.navigate(View::Profile);
        state.select_profile_section(Some(ProfileSection::Preferences));
        let mut app = Runtime::new(
            state,
            view,
            (1280.0, 860.0),
            Env {
                system_dark: false,
                scale: 1.0,
            },
        );
        app.frame(0.0);
        let formats = app.presented("profile-preferences-formats").unwrap().0;
        let notes = app.presented("profile-preferences-notes").unwrap().0;
        assert!(
            notes[1] >= formats[1] + formats[3],
            "expected Notes below Formats: formats={formats:?}, notes={notes:?}"
        );
    }
}
