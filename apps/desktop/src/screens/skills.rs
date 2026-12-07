//! Subagents › Skills: the application-owned skill library and agent/subagent assignments.

use coderune_agents::CliAgentId;
use coderune_app::SKILL_CATALOG;
use coderune_domain::InstalledSkill;
use coderune_ui::components::{self as ui, PushButtonExt};
use coderune_ui::theme;
use rune::{col, row, text, El};
use rune_kit::{Button, ButtonVariant, Kit};

use crate::app::CoderuneApp;
use crate::widgets::{option_chip, primary_enabled, secondary, text_input};

pub(super) fn skills(s: &CoderuneApp, k: &Kit) -> El {
    let busy = s.skill_install_busy();
    let can_install = !busy && !s.skill_command.text.trim().is_empty();
    let install = primary_enabled(
        "Install",
        can_install,
        CoderuneApp::install_skill_command,
        k,
    )
    .key("install-skill");
    let command = text_input(
        &s.skill_command,
        "npx skills add owner/repo --skill name",
        "Skill install command",
        |s| &mut s.skill_command,
        k,
    );
    let mut add = col()
        .w_full()
        .gap(12.0)
        .py(20.0)
        .child(ui::field(
            "Install from skills.sh",
            Some(
                "Paste an `npx skills add` command. Coderune reads the source itself and keeps the files in its own data folder, never in the project.",
            ),
            command,
        ))
        .child(row().items_center().gap(10.0).child(install));
    if busy {
        add = add.child(ui::subtle("Fetching the source and installing…"));
    }
    if let Some(workspace) = s.workspace.as_ref() {
        let folder = workspace.skills_root();
        add = add.child(
            ui::settings_row(
                "Skill library",
                Some(
                    "Installed folders live here, separate from every project and agent directory."
                        .to_string(),
                ),
                secondary("Open folder", move |s| s.open_settings_folder(&folder), k)
                    .key("open-skill-folder"),
            )
            .key("skill-library-folder"),
        );
    }

    let installed = s
        .workspace
        .as_ref()
        .map(|workspace| workspace.skills.as_slice())
        .unwrap_or(&[]);
    let installed_card = if installed.is_empty() {
        ui::settings_card(
            k,
            "skills-installed-card",
            [ui::empty_state(
                Some(&coderune_ui::icons::CUBE),
                "No skills installed",
                "Install one from the command above or from the popular list. Installed folders stay in Coderune's data folder.",
                None,
            )],
        )
    } else {
        ui::settings_card(
            k,
            "skills-installed-card",
            installed
                .iter()
                .flat_map(|skill| [skill_row(skill, k), agent_row(skill)])
                .collect::<Vec<_>>(),
        )
    };

    let popular = SKILL_CATALOG.iter().map(|entry| {
        let source = entry.source;
        let skill = entry.skill;
        let already_installed = installed
            .iter()
            .any(|item| item.slug == entry.skill && item.source == entry.source);
        let control = if already_installed {
            ui::badge("Installed", k)
        } else {
            Button::new("Install")
                .disabled(busy)
                .on_press(move |s: &mut CoderuneApp| s.install_catalog_skill(source, skill))
                .build_push(k)
                .key(format!("catalog-install-{}", entry.id))
        };
        ui::settings_row(
            entry.name,
            Some(format!("{} · {}", entry.source, entry.description)),
            control,
        )
        .key(format!("catalog-skill-{}", entry.id))
    });

    col()
        .w_full()
        .gap(32.0)
        .child(ui::settings_section(
            k,
            "skills-add",
            Some("Add a skill"),
            ui::settings_card(k, "skills-add-card", [add]),
        ))
        .child(ui::settings_section(
            k,
            "skills-installed",
            Some("Installed skills"),
            installed_card,
        ))
        .child(ui::settings_section(
            k,
            "skills-popular",
            Some("Popular skills"),
            ui::settings_card(k, "skills-popular-card", popular),
        ))
}

fn skill_row(skill: &InstalledSkill, k: &Kit) -> El {
    let id = skill.id.clone();
    let remove_id = id.clone();
    let remove = Button::new("Remove")
        .variant(ButtonVariant::Danger)
        .on_press(move |s: &mut CoderuneApp| s.remove_skill(&remove_id))
        .build_push(k)
        .key(format!("remove-skill-{id}"));
    let detail = format!(
        "{} · {} · {}",
        skill.description,
        skill.source,
        skill
            .commit
            .as_deref()
            .map(|commit| &commit[..commit.len().min(8)])
            .unwrap_or("unpinned")
    );
    ui::settings_row(
        &format!("{}/{}", skill.collection, skill.name),
        Some(detail),
        remove,
    )
    .key(format!("skill-{id}"))
}

fn agent_row(skill: &InstalledSkill) -> El {
    let id = skill.id.clone();
    let chips = CliAgentId::ALL.into_iter().map(|agent| {
        let skill_id = id.clone();
        let agent_key = agent.key().to_string();
        let selected = skill.agent_enabled(agent.key());
        option_chip(
            format!("skill-{id}-agent-{}", agent.key()),
            agent.label(),
            selected,
            move |s: &mut CoderuneApp| {
                s.set_skill_agent(&skill_id, &agent_key, !selected);
            },
        )
    });
    col()
        .w_full()
        .gap(8.0)
        .py(16.0)
        .child(text("Used by").font(theme::SETTINGS_ROW_TITLE).color(theme::ink()))
        .child(
            text("Toggle the coding agents that may discover this skill. The folder is not copied into any project.")
                .font(theme::SETTINGS_ROW_DESCRIPTION)
                .color(theme::muted())
                .wrap(),
        )
        .child(row().w_full().flex_wrap().gap(6.0).children(chips))
        .key(format!("skill-agents-{id}"))
}
