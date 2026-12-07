//! Built-in visible subagent catalog and avatar registration.
//!
//! Hidden system subagents such as developer onboarding are intentionally
//! excluded from the user-facing workspace roster (ADR 0011).

use coderune_avatars::{BotAvatarStage, BotAvatarState, BotAvatarType};

pub(crate) struct BuiltinSpecialist {
    pub(crate) id: &'static str,
    pub(crate) name: &'static str,
    pub(crate) purpose: &'static str,
    pub(crate) default_skills: &'static [&'static str],
    pub(crate) avatar: BotAvatarType,
}

/// Built-in visible specialists (ADR 0004, ADR 0011–0014).
pub(crate) const BUILTIN_SPECIALISTS: &[BuiltinSpecialist] = &[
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
