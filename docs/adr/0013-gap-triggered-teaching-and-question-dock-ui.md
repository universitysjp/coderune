# Gap-triggered teaching subagent and `.or`-aligned Question Dock UI

Status: accepted

The **Teacher** subagent triggers automatically when Coderune detects a **knowledge gap** between the developer's profile/learning evidence and concepts introduced in generated or reviewed code—in addition to post-verification teaching from `ADR 0004`. To prevent cognitive overload during focused coding (a core requirement of the research proposal), intervention timing is gated by interaction state (**Focused**, **Reviewing**, **Waiting/Idle**, **Conversational**): non-critical prompts are suppressed during active coding and surfaced during review or natural waiting periods, always with an explicit dismiss/skip action.

Interactive questions across onboarding, project setup, assumption clarification, and gap-triggered teaching adopt the **Question Dock** and overlay hierarchy from the reference OpenCode Rune app (`.or`): an in-place composer-morph surface (Classic two-part card with tucked footer tray and `1–9` keycaps, or Composer-Integrated preset card + bottom answer bar) capped at 60% pane height so surrounding code or chat remains visible, paired with keyboard-first navigation (`1–9`, `↑/↓`, `Space`, `Enter`/`⌘↵`, `Esc`), segmented progress bars, and explicit state machines for in-flight reply handling.

## Considered Options

- **Blocking centered modal popups for every question**: Obscures the code diff or chat transcript the developer needs to read in order to answer accurately.
- **Post-verification-only teaching (previous ADR 0004 scope)**: Missed real-time knowledge-gap opportunities during coding/build waits and did not deliver the research proposal's Loop B contextual quizzes.

## Consequences

- Answers from gap-triggered questions and optional quizzes are recorded as **Learning evidence** linked to the exact code snapshot, kept distinct from the self-reported **Developer baseline**.
- Developers can escalate any question popup into an isolated "Learn More" teaching sub-chat that cannot modify production files.
- `crates/ui` aligns its overlay, dialog size, popover, focus-ring, and dock primitives with `.or` (`docs/architecture/or-ui-alignment-spec.md`).

Related: [Defined subagents with inherited model defaults](./0004-task-subagents-and-model-assignments.md), [`.or` UI alignment spec](../architecture/or-ui-alignment-spec.md).
