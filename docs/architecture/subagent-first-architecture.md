# Coderune Subagent-First Architecture

> **Status:** Accepted architectural blueprint  
> **Research foundation:** *Context-Aware Assumption Verification and Shared Context Mechanism for AI Coding Assistants Using Workspace Signals* (`docs/proposal_group_23.pdf`, `docs/presentation.pdf`)  
> **Related ADRs:** [ADR 0003](../adr/0003-application-owned-agent-skills.md), [ADR 0004](../adr/0004-task-subagents-and-model-assignments.md), [ADR 0006](../adr/0006-versioned-personal-context-retrieval.md), [ADR 0008](../adr/0008-native-project-chat.md), [ADR 0011](../adr/0011-subagent-first-workflows-and-hidden-onboarding.md), [ADR 0012](../adr/0012-context-engine-auto-compaction-and-capture-retirement.md), [ADR 0013](../adr/0013-gap-triggered-teaching-and-question-dock-ui.md), [ADR 0014](../adr/0014-skills-tab-in-subagents-and-editable-defaults.md)

---

## 1. Executive Summary

Coderune implements a **local-first, privacy-preserving bidirectional Human–AI shared-context layer** for AI-assisted software development. Grounded in the group research proposal (`proposal_group_23.pdf`), Coderune closes two coupled gaps:

1. **AI-side verification gap (Loop A):** AI coding assistants embed silent assumptions about dependencies, APIs, architecture, configuration, and task constraints. Coderune maintains versioned local workspace context (Tiers 1–3 + project context), extracts assumptions, and verifies them deterministically and contextually against source-backed evidence.
2. **Human-side comprehension gap (Loop B):** Developers accept plausible AI output without fully understanding the underlying concepts or design tradeoffs ("comprehension–performance gap"). Coderune reuses the same verified shared context to detect **knowledge gaps** against the developer's profile, surface low-friction interactive questions at appropriate interaction moments, and record evaluated **learning evidence**.

To deliver both loops without turning the desktop app into a tangle of static forms and manual maintenance windows, Coderune adopts a **subagent-first operating model**:

- **Every major workflow is powered by a specialist subagent** rather than manual form filling or a standalone repository capture window.
- **Developer Onboarding** runs via a **hidden system subagent** (excluded from the `Subagents` workspace view) that interviews the developer, accepts uploaded CV/profile files, persists both source files and derived profile components, and offers a manual fallback toggle.
- **Project Onboarding** runs via a specialist subagent that interviews the developer about a repository, accepts uploaded SRS/architecture/product documents, persists both source files and derived project context components, and offers a manual fallback toggle.
- **The Context Engine Subagent** replaces the standalone `Capture` window: it maintains Tier 1/2/3 shared context, builds `PersonalContextBundle` slices (`ADR 0006`), and **automatically triggers context compaction when an active coding agent's context window reaches ~85%**, preventing "Lost in the Middle" degradation while preserving the full local transcript and provenance.
- **Verification Subagents** run read-only in parallel against a fixed code snapshot alongside canonical local checks (`cargo test`, `bun test`, linters, manifest checks) to emit source-backed verdicts (`Verified`, `Contradicted`, `Insufficient evidence`, `Needs review`) with separate `stale` freshness tracking.
- **The Gap-Triggered Teaching Subagent** automatically triggers when generated or reviewed code introduces concepts missing from or weak in the developer's profile/learning history—gated by interaction state (`Focused`, `Reviewing`, `Waiting/Idle`, `Conversational`)—and presents interactive questions via an **OpenCode Rune (`.or`)-aligned Question Dock**.
- **Skills live as a tab inside `Subagents`** (`Subagents | Skills`), where developers install application-owned skills (`crates/skills`) and assign skills and custom instructions to each subagent. Built-in subagents ship with default installed skills and default instructions that users can customize and reset.

---

## 2. Research Requirements Traceability

The table below maps the core research objectives from `docs/proposal_group_23.pdf` and `docs/presentation.pdf` onto Coderune's subagent-first architecture.

| Research Requirement | Proposal Reference | Subagent-First Architectural Mechanism | Owning Crates |
| --- | --- | --- | --- |
| **Tier 1: Project Context** (language/runtime versions, manifests, config, files, tests, goals, constraints) | §1.2, §3.3, §4.1 | Project Onboarding Subagent (goals, rules, SRS import) + Context Engine Subagent (automated repo/manifest/test/AST ingestion, versioned SQLite snapshots) | `crates/collectors`, `crates/storage`, `crates/app` |
| **Tier 2: Behavioral / Activity Context** (active files, terminal errors, recent git, optional ActivityWatch signals) | §1.2, §3.3, §3.8 | Local signal observer feeding Context Engine + Interaction-State Detector (`Focused`, `Reviewing`, `Waiting/Idle`, `Conversational`) | `crates/collectors`, `crates/app` |
| **Tier 3: Task & Conversational Context** (active request, recent prompts/replies, decisions, compacted state) | §1.2, §3.3, §4.1 | Native Project Chat (`ADR 0008`) + Context Engine **85% Auto-Compaction Subagent** (prevents "Lost in the Middle" degradation) | `crates/agents`, `crates/storage`, `crates/app` |
| **Developer Baseline & Skill Profile** (self-reported baseline separate from demonstrated mastery) | §4, Presentation p.14–18 | Hidden Developer Onboarding Subagent (interactive Q&A + CV upload & storage) + `PersonalContextBundle` (`ADR 0006`) | `crates/domain`, `crates/storage`, `crates/app` |
| **Loop A: Assumption Extraction & Verification** (deterministic checks first, context-aware secondary verification, 4 verdicts + `stale`) | §3.5, §3.6, §4.1 | Verification Subagents (`Claim extractor`, `Code verifier`, `Impact analyst`) + Canonical Check Runner on fixed code snapshot | `crates/domain`, `crates/agents`, `crates/app` |
| **Loop B: Human-Side Alignment & Adaptive Interaction** (progressive disclosure, non-interrupting timing, evidence on demand) | §3.7, §3.8, §3.9 | Interaction-State Detector + `.or`-aligned Question Dock (Classic & Composer-Integrated) + inline Evidence Disclosure | `crates/ui`, `apps/desktop`, `crates/app` |
| **Knowledge-Gap Detection & Gamified Learning** (compare diff concepts vs. skill profile, optional contextual quizzes, Learn More sub-chat, skill profile update) | §3.9, §4.1 Stage 04–05, Presentation p.18 | Gap-Triggered Teaching Subagent (`Teacher` + `Learning evaluator`) surfacing Question Dock quizzes, recording `Learning evidence`, escalating to isolated learning sub-chat | `crates/domain`, `crates/storage`, `crates/app`, `apps/desktop` |
| **Local-First Privacy & Explicit Egress Policy** (no silent cloud upload, explicit consent, audit log) | §1.2, §3.2, Presentation p.14–16 | SQLite system of record, application-owned `<data>/skills`, explicit sharing preview & egress log before outbound model calls | `crates/storage`, `crates/skills`, `crates/app` |
| **Three-Condition Study Support (C1 / C2 / C3)** (Baseline AI, AI + Verification, Full Bidirectional Shared Context) | §3.10, Presentation p.13, p.19 | Feature-flagged study profiles & local experiment logger recording task timing, verification events, interventions, dismissals, and quiz outcomes | `crates/domain`, `crates/storage`, `crates/app` |

---

## 3. System Topology & Crate Boundaries

Coderune preserves its strict workspace layering (`AGENTS.md`, `ADR 0005`): **screens never own domain data, and service crates never import UI crates.**

```mermaid
flowchart TB
    subgraph UI["Desktop Presentation (apps/desktop + crates/ui + crates/avatars)"]
        Shell["Shell & Navigation<br/>(Sidebar / TopBar / Titlebar Tabs)"]
        ChatUI["Project Chat + Question Dock<br/>(.or-aligned Composer Morph)"]
        SubUI["Subagents Workspace<br/>(Subagents Tab | Skills Tab)"]
        OnbUI["Onboarding Flow<br/>(Hidden Subagent Q&A + File Drop + Manual Toggle)"]
        CtxPanel["Chat Side Panel<br/>(Shared Context, Verdicts, Docs)"]
    end

    subgraph App["Application Orchestration (crates/app)"]
        Orch["Subagent Orchestrator & Run Queue"]
        CtxEng["Context Engine & 85% Compaction Controller"]
        VerifyEng["Verification Coordinator & Canonical Checks"]
        TeachEng["Gap Detector & Interaction-State Gate"]
        SkillSvc["Skill Installer & Subagent Binding Service"]
    end

    subgraph Core["Framework-Independent Core Crates"]
        Domain["crates/domain<br/>(Entities, State Machines, Policies, Contracts)"]
        Storage["crates/storage<br/>(SeaORM / SQLite + FTS5 + Audit Log)"]
        Collectors["crates/collectors<br/>(Repo, Git, CV/SRS Extract, Activity Signals)"]
        Agents["crates/agents<br/>(Codex, Claude Code, OpenCode, Antigravity)"]
        Skills["crates/skills<br/>(Pure-Rust Git Fetch, SKILL.md Validation, Hash)"]
    end

    UI --> App
    App --> Domain
    App --> Storage
    App --> Collectors
    App --> Agents
    App --> Skills
    Storage --> Domain
    Collectors --> Domain
    Agents --> Domain
    Skills --> Domain
```

### Invariant Boundaries

1. **`crates/domain` is pure Rust:** Holds all domain types, explicit state machines (following `.or`'s `enum State` + `step(&mut State, Event) -> Effects` pattern), verification contracts, context sharing policies, and subagent/skill models. Zero I/O, zero UI imports.
2. **`crates/storage` is the single local system of record:** SQLite via SeaORM + FTS5. Every profile version, saved CV/SRS artifact, context snapshot, compaction handoff, verification verdict, learning evidence record, and subagent override lives here with full provenance.
3. **`crates/agents` owns external provider protocols:** Structured sessions for Codex App Server, Claude Code stream JSON, OpenCode HTTP/ACP, and Antigravity ACP (`ADR 0008`). Adds token/window usage reporting and subagent prompt/skill delivery without ever leaking provider credentials into Coderune.
4. **`crates/skills` owns application-scoped skill packages:** Pure-Rust installer under `<data>/skills/<collection>/<slug>` with `.previous` rollback and `skills-lock.json`-compatible SHA-256 hashes (`ADR 0009`). Never writes into a developer's project repository.
5. **`apps/desktop` stays thin:** `src/app.rs` holds reactive view state, `src/app/actions/*` executes transitions against `coderune_app::Workspace`, `src/forms/*` handles manual-fallback draft conversions, and `src/screens/*` renders pure views over `&CoderuneApp`.

---

## 4. Subagent Catalog, Visibility Tiers & Editable Defaults

### 4.1 Visibility Tiers

Not every subagent belongs in the user-facing **Subagents** workspace list:

| Visibility Tier | Appears in `Subagents` Tab? | User Can Edit Skills & Instructions? | Examples |
| --- | --- | --- | --- |
| **`SystemHidden`** | **No** | Managed internally (resettable; no clutter in workspace roster) | **Developer Onboarding Subagent** |
| **`BuiltinVisible`** | **Yes** | **Yes** — ships with default installed skills, default instructions, default avatar & model assignment; user overrides preserved across app updates with one-click **Reset to default** | **Project Onboarding**, **Context Engine**, **Claim Extractor**, **Code Verifier**, **Impact Analyst**, **Teacher**, **Learning Evaluator** |
| **`UserDefined`** | **Yes** | **Yes** — full CRUD (name, purpose, bot avatar, instructions, assigned skills, model assignment) | Developer-created custom specialists |

### 4.2 Built-in Subagent Roster

| Subagent ID | Visibility | Default Role | Default Coderune Skills | Can Modify Repo Files? |
| --- | --- | --- | --- | --- |
| `coderune.onboarding.developer` | `SystemHidden` | Conducts first-run developer onboarding via interactive Question Dock / Q&A; ingests uploaded CVs/resumes, derives structured profile fields for user confirmation, saves both file and profile. | `coderune/onboarding-developer` | No |
| `coderune.onboarding.project` | `BuiltinVisible` | Onboards a new project via interactive Q&A; ingests uploaded SRS, PRD, and architecture docs; derives goals, domain rules, acceptance criteria, constraints, and collection scope; saves both files and project context. | `coderune/onboarding-project`, `coderune/context` | No |
| `coderune.context.engine` | `BuiltinVisible` | Maintains Tier 1/2/3 shared context snapshots, prepares `PersonalContextBundle` slices, and runs **85% auto-compaction** to distill long coding sessions into grounded handoffs. | `coderune/context`, `coderune/compaction` | No |
| `coderune.verify.claims` | `BuiltinVisible` | Extracts explicit, testable assumptions anchored to a fixed code snapshot and diff (`Environment`, `Dependency`, `Input`, `Behavioral`, `Configuration`, `API/Framework`). | `coderune/verify` | No |
| `coderune.verify.code` | `BuiltinVisible` | Verifies extracted claims against deterministic canonical check outputs, repository context, and project rules, emitting source-backed verdicts (`Verified`, `Contradicted`, `Insufficient evidence`). | `coderune/verify` | No |
| `coderune.verify.impact` | `BuiltinVisible` | Analyzes cross-file regression risks, affected modules, and contract breaks on the reviewed snapshot. | `coderune/verify` | No |
| `coderune.teach.gap` | `BuiltinVisible` | Detects concepts in generated/reviewed code that diverge from the developer's profile & learning evidence; generates concise, interaction-state-gated Question Dock prompts and optional Learn More sub-chats. | `coderune/teach` | No (strictly isolated from production writes) |
| `coderune.teach.evaluator` | `BuiltinVisible` | Evaluates developer answers to quizzes, explanations, and prediction prompts, recording structured `Learning evidence` linked to the code snapshot without overwriting the self-reported baseline. | `coderune/teach` | No |

### 4.3 Editable Defaults & Override Resolution

Built-in subagents ship immutable **default definitions** embedded with the Coderune release (versioned `default_revision`). When a user edits a subagent's instructions, assigned skills, bot avatar, or default model assignment, Coderune stores a sparse **override record** in SQLite:

- `effective_instructions = override.instructions.unwrap_or(builtin.default_instructions)`
- `effective_skills = override.skill_bindings.unwrap_or(builtin.default_skill_bindings)`
- `effective_model = override.model_assignment` (inherits global fallback if unset, with explicit `Unavailable` recovery per `docs/skills-verification-design.md`)
- Upgrading Coderune updates `builtin.default_*` without clobbering user edits. The UI displays a subtle `"Customized"` indicator and a **Reset to defaults** action whenever an override differs from the shipped template.
- **Active run pinning (`ADR 0004`):** Starting a `SubagentRun` snapshots its exact model assignment, resolved instructions, and installed skill content hashes (`computedHash`) so editing defaults mid-run never mutates an in-flight audit record.

---

## 5. Core Subagent Workflows

### 5.1 Developer Onboarding (Hidden System Subagent)

Replaces the rigid 4-field static onboarding dialog with an interactive, subagent-led onboarding flow (with an explicit **"Switch to manual form"** toggle so developers without a connected coding agent are never blocked):

1. **Trigger:** First launch when no confirmed `DeveloperBaseline` exists (or re-triggered from Profile → "Update with assistant").
2. **File attachment (optional):** User drops or picks a CV / resume / portfolio file (`.pdf`, `.docx`, `.md`, `.txt`, up to 20 MiB). Coderune extracts text locally (`crates/collectors`) and saves the original file artifact + metadata in application-owned storage (`<data>/attachments/profile/<id>/`) with SHA-256 provenance.
3. **Interactive Question Flow:** The hidden `coderune.onboarding.developer` subagent inspects any attached files, asks only the missing or ambiguous baseline questions through the `.or`-aligned Question Dock (display name/pseudonym, experience stage, self-reported skills, learning goals, preferred explanation depth), and presents a structured **Derived Profile Preview** card.
4. **Confirm & Save:** User reviews, edits any field inline if desired, and confirms. Coderune atomically persists the versioned `DeveloperProfile`, rebuilds the `profile_context_entries` projection (`ADR 0006`), and links the saved CV attachment(s).
5. **Visibility invariant:** `coderune.onboarding.developer` never appears in the `Subagents` workspace screen.

### 5.2 Project Onboarding Subagent

Replaces static project-creation forms and the disconnected `Documents` import workflow for project setup:

1. **Trigger:** Clicking **New project** (`+`) and selecting a repository folder (or clicking **Onboard with subagent** in Project Settings).
2. **Initial local scan:** Before prompting, Coderune runs a fast Tier-1 local scan (manifests, languages, top-level structure, `AGENTS.md`, `README.md`) so the subagent does not ask questions already answered by the repo.
3. **File attachment (optional):** User attaches SRS documents, PRDs, architecture specs, or rubric files. Files are extracted locally and stored in `<data>/attachments/projects/<project_id>/` with provenance.
4. **Interactive Question Flow (with manual toggle):** `coderune.onboarding.project` asks targeted questions via the Question Dock (business goals, domain constraints, acceptance criteria, canonical check commands, scope exclusions) and derives structured **Project Context Components** (Purpose, Goals, Business Rules, Constraints, Acceptance Criteria, Canonical Checks, Scope).
5. **Review & Persist:** User confirms the derived components (or switches to the manual field editor toggle at any time). Both the saved source files and the structured versioned project context are persisted in SQLite.

### 5.3 Context Engine Subagent & 85% Auto-Compaction

Replaces the standalone `Capture` workspace screen with continuous, subagent-managed shared context:

```mermaid
sequenceDiagram
    participant Dev as Developer (Project Chat)
    participant Chat as Chat Session Controller
    participant Agent as Coding Agent Adapter
    participant Ctx as Context Engine Subagent
    participant DB as SQLite System of Record

    Dev->>Chat: Sends coding prompt
    Chat->>DB: Fetch Tier 1/2/3 + PersonalContextBundle (ADR 0006)
    Chat->>Agent: Send turn (with grounded context slice)
    Agent-->>Chat: Stream reply + token/window usage telemetry
    Chat->>Ctx: Report context_utilization = used_tokens / max_window
    alt utilization >= 0.85
        Chat-->>Dev: Show non-blocking Activity Capsule ("Compacting context…")
        Ctx->>DB: Read local transcript, verified assumptions, project decisions, active diff
        Ctx->>Ctx: Distill structured CompactionHandoff (preserving provenance)
        Ctx->>DB: Save CompactionSnapshot (immutable, linked to message range)
        Chat->>Agent: Open fresh provider session seeded with CompactionHandoff
        Chat-->>Dev: Insert subtle timeline divider ("Context compacted · 86% → 19%")
    end
```

#### Key Design Rules for 85% Auto-Compaction

1. **Utilization measurement:** Each provider adapter in `crates/agents` reports exact `(input_tokens, cached_tokens, output_tokens, context_window_limit)` when the protocol emits usage events (Codex App Server, Claude Code stream JSON, OpenCode/Antigravity ACP). When a provider omits window limits or token counts, Coderune falls back to a model-table window lookup plus a calibrated token estimator (`chars / 3.8` + tool-payload overhead) and marks the reading as `Estimated`.
2. **Trigger threshold:** Default trigger is **85%** (`compaction_threshold = 0.85`, configurable in Context Engine subagent settings between 70% and 95%). Compaction runs **between turns** (right after a turn finishes or right before dispatching the next turn if the pending prompt would cross 85%) so it never interrupts mid-stream generation.
3. **Structured Compaction Artifact (`CompactionSnapshot`):** Instead of an opaque free-text summary, the Context Engine subagent outputs a structured handoff containing:
   - Active task objective & acceptance criteria
   - Verified facts & decisions (with evidence links — never promoting unverified claims to verified)
   - Modified files, open errors, and canonical check status
   - Active constraints & user preferences from the current `PersonalContextBundle`
   - Explicit pointer to the archived message range IDs in SQLite
4. **Zero local history loss:** The local chat transcript in SQLite remains 100% intact and scrollable (`Load earlier messages`). Only the external `provider_session_id` rolls over to a fresh session seeded with the `CompactionSnapshot`, solving the research proposal's "Lost in the Middle" problem (`presentation.pdf` p.6).
5. **Automated Workspace Capture:** Tier-1 repository snapshots refresh automatically on git HEAD / dirty-tree fingerprint changes (debounced) or before verification runs, removing the need for a dedicated `Capture` screen in primary navigation. Manual snapshot inspection and scope overrides remain accessible inside Project Settings.

### 5.4 Verification Subagents (Loop A)

Follows `ADR 0004`, `docs/skills-verification-design.md`, and `proposal_group_23.pdf` §3.5–3.6:

1. Capture an immutable code snapshot + git diff (`SnapshotRef`) and run configured **canonical checks** locally (`cargo check`, `pytest`, `bun test`, linters).
2. Dispatch `Claim extractor`, `Code verifier`, and `Impact analyst` in parallel (read-only) against that exact snapshot + canonical check outputs + Tier 1/2/3 shared context.
3. Combine deterministic checks first (package manifests, runtime versions, paths, test/lint exit codes), then context-aware subagent findings.
4. Compute per-claim verdicts (`Verified`, `Contradicted`, `Insufficient evidence`, `Needs review`) and overall verdict with separate `stale` freshness whenever code or requirements mutate.
5. Surface a minimal-first summary card in the chat timeline / side panel (progressive disclosure per `proposal_group_23.pdf` §3.7), expanding supporting evidence on demand.

### 5.5 Gap-Triggered Teaching Subagent (Loop B)

Connects the verified implementation to the developer's personal skill growth without disrupting flow:

1. **Concept Extraction & Gap Detection:** Whenever a coding turn completes or verification finishes, `coderune.teach.gap` extracts key technical concepts present in the generated diff (e.g., `JWT token signing`, `SQLite FTS5 triggers`, `Rust Pin/Unpin`) and compares them against:
   - The developer's **self-reported baseline** (`DeveloperProfile`), and
   - Existing **demonstrated mastery** (`LearningEvidence` records).
   Concepts that are absent, marked beginner/unfamiliar, or contradicted in recent verification form candidate **Knowledge Gaps**.
2. **Interaction-State Gating (`proposal_group_23.pdf` §3.8–3.9):**
   - **`Focused`** (active typing/editing): Suppress non-critical teaching popups; queue them silently as a subtle badge on the Activity Capsule. Only critical `Contradicted` verification alerts surface.
   - **`Reviewing`** (inspecting diff/reply) & **`Waiting/Idle`** (agent generating, tests/builds running): Surface the top queued knowledge-gap question in the **Question Dock** (1–3 targeted questions or an optional short contextual quiz).
   - **`Conversational`**: Offer inline "Check understanding" or "Learn more" actions.
3. **Question Dock Interaction & Escalation:**
   - Every teaching prompt includes a one-click **Dismiss / Skip** (`Esc`) and never blocks commits or chat submission.
   - Submitting an answer invokes `coderune.teach.evaluator`, which records a `LearningEvidence` entry (`concept`, `prompt`, `response`, `rubric_score`, `snapshot_ref`, `timestamp`) separate from the self-reported baseline.
   - Clicking **Learn More** opens an isolated teaching sub-chat seeded with the concept, diff excerpt, and quiz outcome—strictly read-only against the repository.

### 5.6 Subagents Workspace & Skills Tab (`ADR 0014`)

The `Subagents` workspace screen uses a `.or`-aligned horizontal pill tab strip (`role="tablist"`):

- **Tab 1 — `Subagents`:**
  - Lists all `BuiltinVisible` and `UserDefined` specialists (never `SystemHidden` ones like Developer Onboarding), each paired with its animated **Bot Avatar** (`crates/avatars`, `ADR 0007`), current status (`Idle`, `Working`, `Asleep`), configured default model assignment, assigned skill count, and `"Customized"` badge when overridden.
  - Selecting a subagent opens its detail editor:
    - **Purpose & Bot Avatar** picker
    - **Default Model Assignment** (coding agent connection + model + reasoning effort)
    - **Instructions** editor (with diff/indicator against built-in default + **Reset to default**)
    - **Assigned Skills** checklist/picker drawn from the installed skill library
    - **Recent Runs** audit log (model, pinned skill hashes, duration, status)
- **Tab 2 — `Skills`:**
  - Hosts the application-owned Rust skill installer (`crates/skills`): paste `npx skills add ...` commands, browse the curated catalog, open the `<data>/skills` directory, inspect provenance (`collection/slug`, commit, license, `computedHash`), check/rollback `.previous` revisions, and assign/toggle skills across subagents.

---

## 6. Storage & Data Model Evolution

All new capabilities extend the existing SeaORM/SQLite schema (`crates/storage`) via additive migrations—preserving the existing `context-bridge.sqlite` database path and user data:

| New / Extended Table | Purpose |
| --- | --- |
| `attachments` | Stores metadata & provenance for uploaded CV, SRS, and architecture files saved under `<data>/attachments/` (`id`, `owner_kind`, `owner_id`, `file_name`, `stored_path`, `mime_type`, `byte_size`, `sha256`, `extracted_text_hash`, `created_at`). |
| `subagent_definitions` | Persists user-defined subagents and sparse overrides for built-in subagents (`id`, `slug`, `visibility`, `is_builtin`, `default_revision`, `name`, `purpose`, `avatar_type`, `instructions_override`, `agent_id`, `model_id`, `effort`, `config_json`, `updated_at`). |
| `subagent_skill_bindings` | Join table mapping `subagent_id` ↔ `installed_skill_id` (`enabled`, `source_origin`: `builtin_default` vs `user_added`, `updated_at`). |
| `subagent_runs` | Immutable audit log of every subagent execution (`id`, `subagent_id`, `project_id`, `chat_id`, `snapshot_ref`, `agent_id`, `model_id`, `pinned_instructions_hash`, `pinned_skills_json`, `status`, `started_at`, `finished_at`, `output_json`). |
| `compaction_snapshots` | Records each 85% auto-compaction event (`id`, `chat_id`, `from_message_id`, `to_message_id`, `utilization_before`, `utilization_after`, `handoff_json`, `new_provider_session_id`, `created_at`). |
| `verification_runs` & `verification_claims` | Stores `VerificationBrief`, canonical check results, individual subagent findings, per-claim verdicts, overall verdict, and `stale` invalidation state. |
| `knowledge_gaps` & `learning_evidence` | Tracks detected diff concepts vs. developer profile, interaction-state delivery/dismissal telemetry, evaluated quiz/question attempts, and rubric scores linked to `snapshot_ref`. |
| `study_events` | Optional local-only experiment logger for the C1/C2/C3 research evaluation (task start/end, verification latency, intervention acceptance/dismissal, resume time, egress audit). |

---

## 7. Security, Privacy & Local-First Invariants

1. **No silent cloud egress:** Repository files, CV/SRS attachments, activity signals, and SQLite data stay local unless sent to a developer-selected coding agent under explicit sharing policy (`ADR 0006`) and logged in the egress audit trail.
2. **Never write into project repositories for skills or metadata:** Skills stay in `<data>/skills/<collection>/<slug>`, attachments in `<data>/attachments/`, and database state in `<data>/context-bridge.sqlite`.
3. **Read-only isolation for analysis subagents:** Onboarding, Context Engine, Verification, and Teaching subagents run with read-only workspace access and cannot mutate production source files.
4. **Self-reported vs. demonstrated separation:** Onboarding and CV imports only write to `DeveloperBaseline` / `SelfReportedSkill`; only evaluated attempts produce `LearningEvidence`.
5. **Deterministic authority over embeddings/LLMs:** Verification verdicts are anchored to canonical checks and source-backed records; semantic/FTS5 retrieval is strictly a recall accelerator (`presentation.pdf` p.14, `ADR 0006`).
