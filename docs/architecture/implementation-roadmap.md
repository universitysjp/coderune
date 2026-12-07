# Subagent-First Implementation Roadmap

> **Purpose:** Incremental, ticket-ready engineering guide describing how to build the subagent-first architecture one vertical slice at a time after the Phase 0 UI cleanup (`v0.3.33`).  
> **Companion docs:** [Subagent-First Architecture](./subagent-first-architecture.md) · [`.or` UI Alignment Spec](./or-ui-alignment-spec.md) · [ADRs 0011–0014](../adr/0011-subagent-first-workflows-and-hidden-onboarding.md)

---

## How to Execute This Roadmap

Follow the repository workflow in `AGENTS.md` for every phase below:

1. Run `/to-tickets` (or break each phase into 1–3 tracer-bullet tickets with GitHub Issues in `universitysjp/coderune`).
2. Implement one ticket at a time using `/tdd` (Red–Green–Refactor) and `rust-best-practices`.
3. Add or update headless UI scenes in `apps/desktop/src/app/scenes.rs` and verify visually via `bun run verify:ui`.
4. Run `/code-review`, keep `CHANGELOG.md` and relevant ADRs current, make one focused commit per task, and push.

---

## Phase 0 — UI Cleanup, Documentation & `v0.3.33` Release *(Current Milestone)*

**Goal:** Eliminate existing UI bugs, chrome clutter, and navigation traps, establish the new navigation structure (`Subagents | Skills` tabs, Capture retired from primary nav), publish the architecture docs & ADRs, and ship a clean `v0.3.33` baseline.

- [x] Update `GLOSSARY.md` and record ADRs `0011`–`0014`.
- [x] Publish `subagent-first-architecture.md`, `or-ui-alignment-spec.md`, `implementation-roadmap.md`, and `CHANGELOG.md`.
- [x] Fix `crates/ui` `settings_card` misplaced top hairline bug (`index > 0`), prune dead UI exports, and add `crates/ui` unit tests.
- [x] Fix Settings navigation trap (clicking sidebar/chats/Projects leaves Settings), sidebar active-state bleed, Settings gear shortcut on sidebar footer, TopBar Profile button, and `"Agents"` terminology alignment.
- [x] Retire standalone `Capture` from primary sidebar/top-bar navigation (keep capture controls accessible from Project Settings).
- [x] Move `Skills` out of `Settings` into a `.or`-aligned **`Subagents | Skills`** pill-tabbed Subagents workspace screen, showing built-in subagent previews with Bot Avatars on the `Subagents` tab and the working Rust skill installer on the `Skills` tab.
- [x] Fix screen bugs across `home.rs`, `chat_panel.rs`, `onboarding.rs`, `profile.rs`, `documents.rs`, `settings.rs`, and `scenes.rs`; clean up direct field mutations in screens.
- [x] Verify (`bun run test`, `bun run lint`, `bun run check`, `bun run verify:ui`), bump to `v0.3.33`, and push.

---

## Phase 1 — Subagent Registry, Editable Defaults & Per-Subagent Skill Bindings

**Goal:** Turn the `Subagents` tab from static preview cards into a persisted, editable registry backed by SQLite, with real per-subagent skill assignments and default reset semantics.

### Suggested Tickets
1. **Ticket 1.1 — Domain & Storage for Subagent Definitions + Skill Bindings (`crates/domain`, `crates/storage`)**
   - Add `SubagentVisibility` (`SystemHidden`, `BuiltinVisible`, `UserDefined`), `SubagentDefinition`, `SubagentOverride`, `SubagentSkillBinding`, and `SubagentRun` types to `crates/domain`.
   - Embed built-in default catalog (instructions + default skill slugs + default bot avatar) in `crates/domain` (or `crates/app`) with `default_revision`.
   - Add SeaORM migration creating `subagent_definitions`, `subagent_skill_bindings`, and `subagent_runs`.
   - **Acceptance:** Built-ins resolve defaults when no override exists; overrides survive revision bumps; `reset_subagent_to_defaults(id)` removes overrides cleanly; `SystemHidden` subagents are filtered out of `list_visible_subagents()`.
2. **Ticket 1.2 — Bundled Default Coderune Skills (`crates/skills`, `crates/app`)**
   - Ship built-in Coderune skill definitions (`coderune/onboarding-developer`, `coderune/onboarding-project`, `coderune/context`, `coderune/compaction`, `coderune/verify`, `coderune/teach`) installed into `<data>/skills/coderune/` on boot/upgrade without touching project repos.
   - Expose `assign_skill_to_subagent`, `unassign_skill_from_subagent`, and `list_subagent_skills` on `coderune_app::Workspace`.
   - **Acceptance:** Fresh data dir seeds built-in `coderune/*` skills with valid `SKILL.md` frontmatter and `computedHash`; user edits to bindings persist across restarts.
3. **Ticket 1.3 — Subagents Detail Editor & Bot Avatar Stage (`apps/desktop`)**
   - Wire `screens/subagents.rs` to live `Workspace` state: select any visible subagent to edit instructions, toggle assigned skills, pick default coding agent + model + reasoning effort, choose bot avatar, create custom subagents, or click **Reset to defaults**.
   - Tick `BotAvatarStage` on `View::Subagents` (`app/root.rs`) so subagent avatars animate live (idle/working/asleep).
   - **Verification:** Unit + storage tests, headless scenes (`subagents`, `subagents-editor`, `subagents-skills`), `bun run verify:ui`.

---

## Phase 2 — `.or`-Aligned Question Dock & Overlay Primitives (`crates/ui`, `apps/desktop`)

**Goal:** Build the reusable UI interaction primitives from `or-ui-alignment-spec.md` once so Onboarding, Project Onboarding, Verification, and Teaching all share one polished, keyboard-first interaction surface.

### Suggested Tickets
1. **Ticket 2.1 — Standardized `DialogSize`, `Popover`, `Toast` & `FocusExt` (`crates/ui`)**
   - Implement `DialogSize::{Normal, Tall, Large, XLarge}` + `Fit::{Fixed, Content, Anchored}` and concentric `popover::{MENU, LIST}` helpers.
   - Add Sonner-style toast stack with auto-lift above composer/dock.
   - Add `2pt` keyboard-only focus ring helpers (`focus_default`, `focus_inset`).
2. **Ticket 2.2 — Question Dock Component & Reply State Machine (`crates/domain`, `crates/ui`, `apps/desktop`)**
   - Implement `QuestionBatch`, `QuestionItem`, `QuestionDraft`, and `QuestionReplyState` (`Answering`, `Sending`, `Replied`, `Dismissed`) as a pure state machine in `crates/domain`.
   - Implement both **Classic Question Dock** (two-part card, tucked footer tray `mt -9`, segmented progress bar, minimize chevron, `1–9` keycaps, custom multi-line input, optional file-attach pill strip) and **Composer-Integrated Dock** (borderless merged-corner rows + bottom answer composer) in `crates/ui`.
   - Implement full keyboard choreography (`1–9`, `↑/↓`, `Space`, `Enter`/`⌘↵`, `⌘[`, `Esc`) and collapsible answered timeline row (`"Questions · N answered"`).
   - **Verification:** Pure state-machine unit tests, Rune keyboard interaction tests, headless scenes (`question-dock-classic`, `question-dock-composer`, `question-dock-minimized`, `question-dock-dark`).
3. **Ticket 2.3 — Subagent Activity Capsule & Child Session Bar (`crates/ui`, `apps/desktop`)**
   - Build the `32pt` floating Activity Capsule above the chat composer + popover panel listing active subagent runs with tabular elapsed times and hover-to-Stop controls + `Main session [ESC]` child session bar.

---

## Phase 3 — Subagent-First Developer & Project Onboarding (with File Storage)

**Goal:** Replace static forms as the default path for Developer Onboarding and Project Onboarding while retaining manual fallback toggles and saving uploaded CV/SRS files locally with provenance.

### Suggested Tickets
1. **Ticket 3.1 — Local Attachment Storage & Native File Picker (`crates/domain`, `crates/storage`, `crates/collectors`, `crates/app`)**
   - Add `attachments` table and `<data>/attachments/{profile,projects/<id>}/` storage helper (20 MiB limit, SHA-256 hash, local PDF/DOCX/MD/TXT text extraction via `crates/collectors`).
   - Expose native file picker action in `apps/desktop` using Rune's already-enabled `native-file-dialog` feature.
   - **Acceptance:** Attaching a CV or SRS stores the file copy in `<data>/attachments/`, records provenance in SQLite, extracts text locally, and allows inspecting/removing attachments later.
2. **Ticket 3.2 — Structured Subagent Runner & Skill Delivery (`crates/agents`, `crates/app`)**
   - Add `run_subagent_turn(run_spec)` in `crates/agents` supporting read-only workspace execution, explicit model/effort selection, and skill instruction loading (native adapter skill folder path where supported, deterministic prompt assembly fallback where not).
   - Emit structured JSON outputs validated against typed schemas (question batch vs. derived draft).
   - Record every invocation in `subagent_runs` with pinned skill hashes and model metadata.
3. **Ticket 3.3 — Hidden Developer Onboarding Subagent Flow (`apps/desktop`, `crates/app`)**
   - Wire `coderune.onboarding.developer` (`SystemHidden`) into the onboarding experience using the Classic Question Dock + CV file upload bar + derived profile review card + **"Fill manually instead"** toggle.
   - Ensure `coderune.onboarding.developer` never appears in the `Subagents` tab.
   - **Acceptance:** A user can complete onboarding by uploading a CV and answering 1–3 subagent questions, review the derived baseline, save both CV and profile, OR toggle to manual form with zero connected agents.
4. **Ticket 3.4 — Project Onboarding Subagent Flow (`apps/desktop`, `crates/app`)**
   - Wire `coderune.onboarding.project` into **New project**: pick folder → fast local Tier-1 repo scan → optional SRS/doc upload → interactive Question Dock → derived Project Context preview (goals, business logic, domain rules, acceptance criteria, canonical checks, scope) → confirm & save.
   - Include toggle to manual quick-edit fields. Retire redundant standalone `Documents` workflow once profile/project attachments are viewable in Profile and Project Settings (or keep `Documents` as a read-only attachment library).

---

## Phase 4 — Context Engine Subagent & 85% Auto-Compaction

**Goal:** Automate Tier 1/2/3 shared context maintenance, wire `PersonalContextBundle` (`ADR 0006`) into coding chats, and trigger automatic compaction at ~85% context window utilization.

### Suggested Tickets
1. **Ticket 4.1 — FTS5 Personal Context Retrieval & Bundle History (`crates/storage`, `crates/app`)**
   - Finish Tickets 2–4 from `docs/personal-context-retrieval-spec.md`: SQLite FTS5 query over `profile_context_entries`, purpose-filtered `PersonalContextBundle` assembly (`coding`, `verification`, `explanation`, `quiz`), and bundle provenance persistence.
2. **Ticket 4.2 — Token & Window Telemetry Across Chat Adapters (`crates/agents`, `crates/storage`)**
   - Surface `(used_tokens, max_window_tokens, measurement_kind: Exact | Estimated)` from Codex, Claude Code, OpenCode, and Antigravity streaming turns.
   - Display a quiet context-meter indicator in the chat header / side panel (`e.g. 64% · 128k`).
3. **Ticket 4.3 — 85% Auto-Compaction Subagent & Session Rollover (`crates/domain`, `crates/storage`, `crates/app`, `apps/desktop`)**
   - Add `compaction_snapshots` migration and `CompactionState` machine.
   - When a turn finishes (or before dispatching the next turn) at `>= 85%` window utilization, invoke `coderune.context.engine` (`coderune/compaction` skill) to synthesize a structured `CompactionHandoff` (active goal, verified facts, touched files, open issues, active personal context bundle).
   - Persist `CompactionSnapshot`, roll `provider_session_id` to a fresh session seeded with the handoff, keep full local transcript scrollable, and render a compact timeline divider (`"Context compacted · 86% → 19%"`) plus Activity Capsule status while compacting.
   - Allow manual **"Compact now"** trigger and configurable threshold in `Context Engine` subagent settings.
4. **Ticket 4.4 — Automated Tier-1/Tier-2 Context Ingestion & Retiring Legacy Capture Code (`crates/collectors`, `crates/app`, `apps/desktop`)**
   - Trigger debounced Tier-1 snapshot refresh on git/working-tree fingerprint changes and ingest Tier-2 signals (recent git commits, terminal/check errors, active files, optional ActivityWatch local API).
   - Remove the retired `Capture` screen module once Project Settings displays Context Engine status and snapshot history.

---

## Phase 5 — Verification Subagents & Canonical Checks (Loop A)

**Goal:** Deliver the core research contribution on the AI side: structured assumption extraction, deterministic canonical checks, parallel read-only verification, and source-backed verdicts.

### Suggested Tickets
1. **Ticket 5.1 — Canonical Check Runner & Snapshot Pinning (`crates/collectors`, `crates/storage`, `crates/app`)**
   - Pin exact git commit + working-tree diff (`SnapshotRef`).
   - Run project-configured canonical check commands (`pytest`, `cargo test`, `bun run check`, etc.) and capture command, exit status, duration, and bounded stdout/stderr as shared execution evidence.
   - Support agent-suggested checks with **Run once** and **Save to project checks** actions.
2. **Ticket 5.2 — Parallel Verification Pipeline (`crates/domain`, `crates/storage`, `crates/app`)**
   - Add `verification_runs` and `verification_claims` tables.
   - Run deterministic verifiers first (dependency manifest versions, runtime/Python/Rust versions, file paths, config keys, canonical check results).
   - Dispatch `Claim extractor` → parallel `Code verifier` + `Impact analyst` subagents against the fixed snapshot; aggregate into 4 claim verdicts (`Verified`, `Contradicted`, `Insufficient evidence`, `Needs review`) + overall verdict + `stale` invalidation when workspace fingerprint changes.
   - Handle unavailable subagent models with explicit **Unavailable / Retry / Select another model** recovery (`docs/skills-verification-design.md`).
3. **Ticket 5.3 — Progressive Verification UI in Chat & Side Panel (`apps/desktop`)**
   - Render concise colour-coded verification summary badges (`Verified`, `Unverifiable`, `Contradicted`, `Needs review`, `Stale`) attached to AI turns.
   - Provide on-demand evidence drawer in `chat_panel.rs` showing extracted assumptions, file references, check outputs, conflicting subagent findings, and **Accept / Correct / Reject** controls.

---

## Phase 6 — Gap-Triggered Teaching Subagent & Learning Evidence (Loop B)

**Goal:** Deliver the human-side alignment loop: automatically detect knowledge gaps between generated/reviewed code and the developer's profile, gate interventions by interaction state, and run interactive Question Dock quizzes + Learn More sub-chats.

### Suggested Tickets
1. **Ticket 6.1 — Interaction-State Detector (`crates/domain`, `crates/app`, `apps/desktop`)**
   - Implement lightweight state classifier (`Focused`, `Reviewing`, `Waiting/Idle`, `Conversational`) from local workspace signals (active typing cadence, active build/agent wait, diff/reply inspection, chat interaction).
   - Enforce policy: suppress non-critical teaching popups in `Focused` mode; queue for `Reviewing` or `Waiting/Idle`.
2. **Ticket 6.2 — Concept Extraction & Knowledge-Gap Matcher (`crates/domain`, `crates/storage`, `crates/app`)**
   - Add `knowledge_gaps` and `learning_evidence` tables.
   - After code generation or verification, invoke `coderune.teach.gap` to extract required technical concepts from the diff and match against `DeveloperProfile` + existing `LearningEvidence`.
3. **Ticket 6.3 — Question Dock Teaching Prompts, Quiz Evaluation & Learn More Sub-Chat (`apps/desktop`, `crates/app`)**
   - Surface queued knowledge-gap questions in the `.or`-aligned Question Dock (Composer-Integrated for quick single checks, Classic for 3–10 question contextual quizzes) with one-click **Dismiss / Skip** (`Esc`).
   - Evaluate answers via `coderune.teach.evaluator`, save `LearningEvidence` linked to `SnapshotRef`, update demonstrated skill progress (kept separate from self-reported baseline), and offer **Learn More** to launch an isolated read-only teaching sub-chat with the `Main session [ESC]` bar.
   - Surface learning progress and demonstrated vs. self-reported skills cleanly inside `Profile`.

---

## Phase 7 — Research Study Instrumentation & Evaluation Harness (C1 / C2 / C3)

**Goal:** Support the 15–20 participant controlled within-subject evaluation described in `docs/proposal_group_23.pdf` §3.10.

### Suggested Tickets
1. **Ticket 7.1 — Condition Profiles (`C1 Baseline`, `C2 Verification`, `C3 Shared Context`)**
   - Add a local-only study mode configuration switching between plain project chat (C1), AI + Loop A verification (C2), and full Loop A + Loop B adaptive teaching (C3) without changing the underlying backend.
2. **Ticket 7.2 — Local Experiment Logger & Export (`crates/storage`, `crates/app`)**
   - Persist `study_events` (task start/completion, verification latency, token consumption, false warnings/contradictions, intervention offered/opened/completed/skipped/dismissed, time to resume task, manual edits, egress audit) and export anonymized JSON/CSV bundles for analysis.
3. **Ticket 7.3 — Python Benchmark Task Fixtures & Pilot Run**
   - Package the 3 controlled Python tasks with planted assumption mismatches (dependency, API, config, path, runtime) and verify deterministic + context-aware precision/recall/F1 before running the 2–3 developer pilot.

---

## Dependency Graph Between Phases

```mermaid
flowchart LR
    P0["Phase 0<br/>UI Cleanup & v0.3.33"] --> P1["Phase 1<br/>Subagent Registry & Skills Tab"]
    P0 --> P2["Phase 2<br/>.or Question Dock & Overlays"]
    P1 --> P3["Phase 3<br/>Onboarding Subagents + Files"]
    P2 --> P3
    P1 --> P4["Phase 4<br/>Context Engine & 85% Compaction"]
    P2 --> P4
    P4 --> P5["Phase 5<br/>Verification Subagents (Loop A)"]
    P2 --> P6["Phase 6<br/>Gap-Triggered Teaching (Loop B)"]
    P5 --> P6
    P6 --> P7["Phase 7<br/>Study Harness (C1/C2/C3)"]
```
