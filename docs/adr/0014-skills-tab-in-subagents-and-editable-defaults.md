# Skills tab inside Subagents with per-subagent assignments and editable defaults

Status: accepted

Skill installation and management move out of **Settings › Skills** into a **Skills** tab inside the **Subagents** workspace screen. Managing specialist subagents and managing the skills assigned to them belong in one workspace rather than split between a top-level view and Settings.

Each visible defined subagent ships with built-in default instructions and default installed skills, and developers can assign or unassign any installed skill per subagent, edit a subagent's instructions, and change its default model assignment. Customizations are stored as user overrides over built-in defaults so application updates refresh default templates without overwriting developer edits, and any built-in subagent can be reset to its defaults.

## Considered Options

- **Keep Skills under Settings › Skills with per-coding-agent toggles only (`ADR 0009`)**: Required navigating away from Subagents to install or enable skills and prevented tailoring different skill sets to different specialist roles (e.g., Context Engine vs. Verifier vs. Teacher).
- **Hardcoded non-editable built-in subagent prompts**: Prevented developers and researchers from tuning instructions, skill sets, or experimental conditions without rebuilding the binary.

## Consequences

- Partially supersedes `ADR 0003`, `ADR 0004`, and `ADR 0009` (`0009-settings-as-a-view-and-navigation-layouts.md` and `0009-rust-skill-installer.md`) on navigation placement and skill-binding granularity; application-owned Rust installation (`<data>/skills/<collection>/<slug>`, provenance, `.previous` rollback, never writing into project repos) remains unchanged.
- The **Subagents** screen uses a `.or`-aligned horizontal pill tab strip (`Subagents | Skills`) inside a consistent workspace frame, trimming Settings back to app-wide configuration.
- Per-coding-agent enablement remains supported during the transition until per-subagent skill bindings are wired in storage and runtime adapters.

Related: [Application-owned agent skills](./0003-application-owned-agent-skills.md), [Application-owned skill installation in Rust](./0009-rust-skill-installer.md), [Settings is a view](./0009-settings-as-a-view-and-navigation-layouts.md).
