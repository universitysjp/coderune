# Context engine subagent with 85% auto-compaction retires the standalone Capture window

Status: accepted

Coderune replaces the standalone **Capture** workspace screen with an automated **Context engine** subagent. Maintaining shared context across Tier 1 (repository/project facts), Tier 2 (local activity signals), Tier 3 (task and conversational history), and versioned personal context bundles is an ongoing background responsibility rather than a manual screen developers must remember to open and refresh.

During active coding sessions, the Context engine monitors session context-window utilization and automatically triggers **context compaction** when utilization reaches approximately **85%**. The compaction subagent distills active goals, verified assumptions, architectural decisions, touched files, and unresolved questions into a structured handoff summary, seeding a fresh provider session while preserving the full local transcript and provenance in SQLite.

## Considered Options

- **Dedicated manual Capture window (previous design)**: Forced developers to context-switch to a separate screen to preview, refresh, and inspect repository snapshots, breaking flow and leaving project chats disconnected from fresh context.
- **Rely solely on external provider auto-compaction**: Loses Coderune-owned provenance, mixes unverified assumptions with verified facts, and provides inconsistent compaction behavior across Codex, Claude Code, OpenCode, and Antigravity.

## Consequences

- The **Capture** destination is removed from primary sidebar and top-bar navigation; manual snapshot refresh and capture history remain accessible from Project settings until fully subsumed by the Context engine.
- Directly addresses the "Lost in the Middle" context-degradation failure mode documented in the research proposal while preserving deterministic audit trails and `ADR 0006` personal context bundles.
- Provider adapters in `crates/agents` will report token/window usage metadata where available and fall back to calibrated byte/token estimation when an adapter omits usage telemetry.

Related: [Versioned personal context retrieval](./0006-versioned-personal-context-retrieval.md), [Native project chat](./0008-native-project-chat.md), [Subagent-first architecture](../architecture/subagent-first-architecture.md).
