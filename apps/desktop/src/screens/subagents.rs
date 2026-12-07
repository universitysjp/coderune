//! The subagents screen: reusable specialists and the application-owned skill library.
//!
//! Uses a `.or`-aligned horizontal pill tab strip (`Subagents | Skills`) so skill
//! installation and per-subagent assignment stay in one workspace (ADR 0014).
//! Hidden system subagents such as developer onboarding never appear here (ADR 0011).

use crate::app::{CoderuneApp, SubagentsTab};
use crate::widgets::{secondary, status_alerts};
use coderune_avatars::{BotAvatar, BotAvatarStage, BotAvatarState, BotAvatarType};
use coderune_ui::components as ui;
use coderune_ui::theme;
use rune::{col, row, text, El};
use rune_kit::Kit;

struct BuiltinSpecialist {
    id: &'static str,
    name: &'static str,
    purpose: &'static str,
    default_skills: &'static [&'static str],
    avatar: BotAvatarType,
}

/// Built-in visible specialists (ADR 0004, ADR 0011–0014).
/// Developer onboarding is a hidden system subagent and is intentionally omitted.
const BUILTIN_SPECIALISTS: &[BuiltinSpecialist] = &[
    BuiltinSpecialist {
        id: "subagent-project-onboarding",
        name: "Project onboarding",
        purpose: "Interviews you about a repository, ingests SRS or architecture docs, and derives goals, constraints, and scope.",
        default_skills: &["coderune/onboarding-project", "coderune/context"],
        avatar: BotAvatarType::Clover,
    },
    BuiltinSpecialist {
        id: "subagent-context-engine",
        name: "Context engine",
        purpose: "Maintains shared workspace context and auto-compacts coding sessions at ~85% context window utilization.",
        default_skills: &["coderune/context", "coderune/compaction"],
        avatar: BotAvatarType::Hexagon,
    },
    BuiltinSpecialist {
        id: "subagent-claim-extractor",
        name: "Claim extractor",
        purpose: "Extracts explicit, testable assumptions anchored to each code snapshot and diff.",
        default_skills: &["coderune/verify"],
        avatar: BotAvatarType::Triangle,
    },
    BuiltinSpecialist {
        id: "subagent-code-verifier",
        name: "Code verifier",
        purpose: "Verifies claims read-only against canonical check outputs, repository files, and project rules.",
        default_skills: &["coderune/verify"],
        avatar: BotAvatarType::Droid,
    },
    BuiltinSpecialist {
        id: "subagent-impact-analyst",
        name: "Impact analyst",
        purpose: "Examines affected modules, contract edges, and regression risks on the reviewed snapshot.",
        default_skills: &["coderune/verify"],
        avatar: BotAvatarType::Mech,
    },
    BuiltinSpecialist {
        id: "subagent-teacher",
        name: "Teacher",
        purpose: "Triggers on knowledge gaps between generated code and your profile, surfacing interactive Question Dock prompts.",
        default_skills: &["coderune/teach"],
        avatar: BotAvatarType::Star,
    },
    BuiltinSpecialist {
        id: "subagent-learning-evaluator",
        name: "Learning evaluator",
        purpose: "Evaluates optional answers and quizzes to record demonstrated learning evidence separately from your baseline.",
        default_skills: &["coderune/teach"],
        avatar: BotAvatarType::Blob,
    },
];

pub(crate) fn register_subagent_avatars(stage: &mut BotAvatarStage) {
    for specialist in BUILTIN_SPECIALISTS {
        stage.set(specialist.id, specialist.avatar, BotAvatarState::Idle);
    }
}

pub(crate) fn subagents(s: &CoderuneApp, k: &Kit) -> El {
    let tabs = ui::pill_tabs(
        "subagents-tabs",
        SubagentsTab::ALL.into_iter().map(|tab| {
            let selected = s.subagents_tab == tab;
            ui::pill_tab(
                &format!("subagents-tab-{}", tab.id()),
                tab.label(),
                Some(tab.icon()),
                selected,
                move |s: &mut CoderuneApp| s.select_subagents_tab(tab),
            )
        }),
    );

    let body = match s.subagents_tab {
        SubagentsTab::Specialists => specialists_tab(s, k),
        SubagentsTab::Skills => super::skills::skills(s, k),
    };

    ui::page("subagents-page")
        .child(ui::page_header(
            "Subagents",
            "Reusable Coderune specialists with editable default instructions, model assignments, and assigned agent skills.",
            vec![],
        ))
        .child(tabs)
        .children(status_alerts(s))
        .child(body)
}

fn specialists_tab(s: &CoderuneApp, k: &Kit) -> El {
    let installed_count = s
        .workspace
        .as_ref()
        .map_or(0, |workspace| workspace.skills.len());
    let rows = BUILTIN_SPECIALISTS.iter().map(|specialist| {
        let avatar = s.avatars.view(
            specialist.id,
            BotAvatar::new(specialist.avatar),
            BotAvatarState::Idle,
            32.0,
        );
        let skills_summary = specialist.default_skills.join(" · ");
        row()
            .key(specialist.id)
            .w_full()
            .py(16.0)
            .gap(14.0)
            .items_center()
            .child(avatar)
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(4.0)
                    .child(
                        row()
                            .gap(8.0)
                            .items_center()
                            .flex_wrap()
                            .child(
                                text(specialist.name)
                                    .font(theme::SETTINGS_ROW_TITLE)
                                    .color(theme::ink()),
                            )
                            .child(ui::badge("Built-in", k)),
                    )
                    .child(
                        text(specialist.purpose)
                            .font(theme::SETTINGS_ROW_DESCRIPTION)
                            .color(theme::muted())
                            .wrap(),
                    )
                    .child(
                        text(format!("Default skills: {skills_summary}"))
                            .font(theme::LABEL_SM)
                            .color(theme::faint())
                            .wrap(),
                    ),
            )
            .child(
                secondary(
                    "Skills",
                    |s: &mut CoderuneApp| s.select_subagents_tab(SubagentsTab::Skills),
                    k,
                )
                .key(format!("{}-skills", specialist.id)),
            )
    });

    col()
        .w_full()
        .gap(24.0)
        .child(ui::settings_section(
            k,
            "subagents-list",
            Some("Built-in specialists"),
            ui::settings_card(k, "subagents-list-card", rows),
        ))
        .child(ui::settings_section(
            k,
            "subagents-skills-summary",
            Some("Skill library"),
            ui::settings_card(
                k,
                "subagents-skills-summary-card",
                [ui::settings_row(
                    "Installed agent skills",
                    Some(format!(
                        "{installed_count} skill(s) stored locally in Coderune's application data folder."
                    )),
                    secondary(
                        "Manage skills",
                        |s: &mut CoderuneApp| s.select_subagents_tab(SubagentsTab::Skills),
                        k,
                    )
                    .key("subagents-open-skills"),
                )],
            ),
        ))
}
