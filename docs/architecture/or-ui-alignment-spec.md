# `.or` UI & Interaction Alignment Specification

> **Status:** Accepted UI reference spec for `crates/ui` and `apps/desktop`  
> **Reference source:** Local `.or` checkout (`anomalyco/opencode-rune` — OpenCode Desktop on Rune)  
> **Related ADRs:** [ADR 0005](../adr/0005-desktop-ui-framework.md), [ADR 0009](../adr/0009-settings-as-a-view-and-navigation-layouts.md), [ADR 0010](../adr/0010-two-pane-workspace-pages-and-local-icons.md), [ADR 0013](../adr/0013-gap-triggered-teaching-and-question-dock-ui.md), [ADR 0014](../adr/0014-skills-tab-in-subagents-and-editable-defaults.md)

---

## 1. Purpose

Coderune Desktop is built on the same Rust GPU UI framework (**Rune** + `rune-kit` + `rune-theme-opencode`) as `.or` (`anomalyco/opencode-rune`). Over earlier increments, Coderune accumulated two competing card styles (`rows_card` with drop shadows vs. `settings_card` with crisp 1 pt borders), ad-hoc modal sizing, and legacy empty screens.

This specification captures the exact visual tokens, surface hierarchy, interactive **Question Dock**, **Subagent Activity Capsule**, **Pill Sub-Tabs**, and **State Machine** patterns from `.or` so every upcoming subagent workflow (Onboarding, Project Onboarding, Context Compaction, Verification, and Gap-Triggered Teaching) looks and behaves like a cohesive native desktop application.

---

## 2. Visual Hierarchy: Surfaces, Elevations, Radii & Focus

All tokens live in `crates/ui/src/theme.rs` and resolve consistently in both **Light** and **Dark** themes.

### 2.1 Surface Ladder (from `.or/crates/opencode-ui/src/palette.rs`)

| Semantic Role | `.or` Token | Coderune Usage |
| --- | --- | --- |
| **Shell / Sidebar / Sheet** | `bg_deep` | Window chrome, resizable sidebar, mobile/narrow bottom sheets |
| **Primary Canvas / Base Card** | `bg_base` | Workspace canvas, chat timeline, Question Dock body, light composer, search/picker dialogs |
| **Elevated Card / Popover / Dark Composer** | `layer1` | Dark composer (`composer_fill`), tucked Question Dock footer, popovers, toasts, compact modal cards |
| **Active / Picked Wash** | `layer2` | Selected option card tint (`120 ms` fade), open pill button, active rail item |
| **Keycap / Micro-Badge** | `layer3` | Numeric shortcut keycaps (`1`–`9`), keyboard hint pills |
| **Progress Unanswered Track** | `q.layer4` | Unanswered segments in Question Dock progress bar |

### 2.2 Elevation & Hairline Rules

- **Three elevation tiers** (`p.raised` far=2, `p.floating` far=8, `p.overlay` far=16): combine drop shadow + subtle outer `0.5px` ring (`alpha-light-16` dark / `alpha-dark-12` light) + dark-mode lit top edge (`-0.5px`, `alpha-light-6`).
- **One card family across workspace screens:** Converge legacy `rows_card` onto the crisp `settings_card` surface (`radius.md`, `1px` `card_ring()` border, `SETTINGS_ROW_PAD = 20pt`, hairline `0.5px` rule *strictly between* rows via `index > 0`). Reserve multi-layer drop shadows (`raised` / `floating` / `overlay`) for **interactive floating surfaces**: composer, Question Dock, popovers, subagent capsule, toasts, and dialogs.
- **Concentric radii:** Every nested container computes `outer_radius = inset + inner_radius`:
  - `MENU` popover: `inset 2pt` + `row_radius 4pt` = **`6pt`** surface radius (`row_h 28pt`)
  - `LIST` popover: `inset 6pt` + `row_radius 6pt` = **`12pt`** surface radius (`row_h 32pt`, `row_gap 2pt`)
- **Focus rings (keyboard-only `:focus-visible`):** `2.0pt` `border_focus` (`blue-500` light / `blue-400` dark). Use outside `+2pt` offset (`focus_default`) on standalone buttons/cards and inside `-2pt` inset (`focus_inset`) on clipped rows, tabs, and toolbars. Never use `border_focus` to indicate passive selection.

### 2.3 Typography & Layout Metrics

- **Interface & code fonts:** Inter variable (`440`, `530`, `600`, `670`) + IBM Plex Mono (tabular figures `tnum` on all counters, timers, keycaps, and button badges).
- **Content column widths:** Readable pane max `728pt` (`PANE_MAX`), chat/dock column `696–720pt` (`CONTENT_W = 696`, `DOCK_W = 720`), narrow breakpoint `< 768pt` (sidebar auto-collapse `< 1080pt`).

---

## 3. Question Popups: The Composer-Morph Question Dock

> **Reference:** `.or/crates/session-view/src/dock/{mod.rs, knobs.rs, question/mod.rs, question/classic.rs, question/composer.rs}`, `.or/crates/session-view/src/question_row.rs`, `.or/features/timeline-extras/src/question/reply.rs`

Instead of launching centered blocking modals that cover the code diff or conversation, Coderune presents interactive subagent questions in an **in-place Question Dock** that morphs the bottom composer surface (or anchors at the bottom of the onboarding/workspace view). The transcript/code above remains visible and scrollable, and the dock caps its height at **60% of the pane** with internal scrolling for long questions or option lists.

### 3.1 Two Dock Variants and When Coderune Uses Each

#### Variant A: Classic Question Dock (Primary for Onboarding, Project Setup, and Multi-Question Quizzes)

Best for structured multi-question flows where options have descriptions and users may review or step back across questions:

```text
┌───────────────────────────────────────────────────────────────────┐
│ Question 1 of 4                             ━━━  ━━━  ───  ───  ⌄ │  ← q-header (min_h 28)
│ Which persistence pattern matches this project's architecture?    │  ← 13/16 weight 530
│ Select one option or type your own answer                         │  ← 12/16 faint hint
│                                                                   │
│ ┌───────────────────────────────────────────────────────────────┐ │
│ │ ◉  SQLite via SeaORM with local migrations                [1] │ │  ← q-opt-0 (radius 6,
│ │    Single local database; zero external server required       │ │    raised + layer2 when picked)
│ └───────────────────────────────────────────────────────────────┘ │
│ ┌───────────────────────────────────────────────────────────────┐ │
│ │ ○  PostgreSQL with remote connection pool                 [2] │ │  ← q-opt-1 (bg_base, 0.5px border)
│ └───────────────────────────────────────────────────────────────┘ │
│ ┌───────────────────────────────────────────────────────────────┐ │
│ │ ○  Type your own answer…                                  [3] │ │  ← q-custom (growing TextEdit, max 6 lines)
│ └───────────────────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────────┘
  ┌───────────────────────────────────────────────────────────────┐    ← tucked footer tray (mt -9,
  │ Dismiss [Esc]                         [Back ⌘[]  [Next / ⏎]   │      paint_order -1, layer1 fill)
  └───────────────────────────────────────────────────────────────┘
```

Exact styling metrics from `.or/crates/session-view/src/dock/question/classic.rs`:
- **Body card:** `radius 10`, `fill bg_base`, `elevate(raised)`, padding `pt 8, px 12, pb 12`, `gap 16`.
- **Header (`q-header`):** `min_h 28`, muted `"Question i of N"` title, right-aligned clickable **segmented progress bars** (`20×20` hit area wrapping `14×2` pill bars: `icon_muted` current, `bg_accent` answered, `q.layer4` unanswered), and a **`28×28` minimize chevron** (folds dock down to question text clamped to 3 lines with `0.3s` spring rotation so the user can inspect full code behind it).
- **Option cards (`q-opt-{i}`):** `gap 6` vertical stack, `radius 6`, `padding 10`, `gap 8`, `bg_base` + `0.5px` inset `border`; hover `layer1`; **picked** elevates to `raised` + `layer2` wash (`120 ms` ease, instant on keyboard). Left slot: `16×16` radio (`radius 8`, `6×6` dot) or checkbox (`radius 4`, check icon) filled `bg_accent`. Right slot: numeric **keycap** (`14×14+`, `radius 2`, `10pt` `tnum` `1..9`, `layer3` fill → `1px` inset `border_strong` when picked).
- **Custom answer row (`q-custom`):** Same card + multi-line growing `TextEdit` (`13/18`, up to 6 lines = `108pt` max scroll) with inner `1px` inset `focus` ring while active.
- **Tucked footer tray:** `mt -9` (`TUCK`), `paint_order(-1)` so body shadow casts cleanly onto the tray, bottom corners `[0, 0, 10, 10]`, `fill layer1`, `0.5px` `border`, padding `pt 16, pb 8, px 8`. Left: `Dismiss` (`GhostMuted`, tooltip `Esc`). Right (`gap 8`): `Back` (`Neutral`, `⌘[` / `Alt+←`) + `Next` (`Neutral`) or `Submit` (`Contrast`, `⏎` / `⌘⏎`).

#### Variant B: Composer-Integrated Dock (Fast Single-Question Gap Checks & Clarifications)

Best for single-question teaching nudges or quick assumption checks during Waiting/Idle or Review mode:
- **Top preset card** (`radius 10`, `bg_base`, `elevate(raised)`, `pt 10, pb 6, px 16`): inline question title left + progress bars & `28×28` `×` Dismiss button right; **borderless option rows** (`min_h 34`, `px 10`, `py 6`, `gap 10`) with flat `layer1`/`layer2` fills and **smart corner merging** (`0px` inner corners between adjacent picked rows, `6px` outer).
- **Bottom answer composer card** (`8pt` gap below, `radius 12`, `padding 8`, `composer_fill`, `elevate(raised)`): always-ready free-text answer box on the left + single `28×28` icon-only advance/submit button (`arrow-right` Neutral or `arrow-up` Submit) on the right.

### 3.2 Keyboard Choreography & Reply State Machine

Every Question Dock in Coderune supports identical keyboard control:

| Key | Behavior |
| --- | --- |
| `1`–`9` | Instant-select option `N` (in single-select mode, advances or readies submit) |
| `↑` / `↓` / `Home` / `End` | Move option highlight |
| `Space` | Toggle highlighted option (checkbox or radio) |
| `Enter` / `⌘↵` | Pick + advance to next question, or submit on final question (jumping to first missing required tab if incomplete) |
| `⌘[` / `←` / `→` | Move between questions in multi-question flow |
| `Esc` | Exit custom text field first; second `Esc` dismisses/skips the dock |
| Any printable key on custom row | Focuses custom answer input immediately |

**Explicit Reply State Machine** (from `.or/features/timeline-extras/src/question/reply.rs`):

```rust
pub enum QuestionReplyState {
    Answering { active_index: usize, drafts: Vec<QuestionDraft>, minimized: bool },
    Sending { drafts: Vec<QuestionDraft>, started_at: Instant }, // 30s timeout; disables inputs
    Replied { summary: AnsweredQuestionsSummary },               // collapses into timeline row
    Dismissed,                                                   // renders faint "Questions dismissed"
}
```

If submission fails or times out, state returns to `Answering` with all `drafts` preserved and shows a non-blocking toast with a retry action.

### 3.3 Answered Timeline Row & File Drop Extension

- **Answered row (`question_row.rs`):** Once answered in a chat or onboarding flow, the dock collapses into a compact collapsible timeline card: `"Questions · N answered"` with stacked muted question / base answer pairs (or right-aligned faint `"Questions dismissed"` when skipped).
- **Onboarding file attachment extension:** When used for Developer Onboarding or Project Onboarding, the dock footer tray includes an **Attach file** (`+` / paperclip) action accepting `.pdf`, `.docx`, `.md`, `.txt` (CVs, SRS, architecture docs), displaying attached files as removable pills above the options with local extraction status.

---

## 4. Subagent Activity Capsule & Child Session Bar

> **Reference:** `.or/features/subagents/src/{lib.rs, reply.rs}`

Whenever background subagents run (Context Engine auto-compacting at 85%, Verification subagents checking a snapshot, Teaching subagent scanning for gaps), Coderune never pops up intrusive spinners across the whole screen:

1. **Floating Activity Capsule** (`32pt` tall pill, `px 10`, `gap 8`, `composer_fill`, `elevate(raised)`, docked `8pt` above the composer):
   - Shows a `16pt` radar/activity ring + tabular count summary (e.g., `"2 verifying · 1 compacting"` or `"1 learning prompt ready"`).
2. **Activity Popover Panel** (opens `8pt` above the capsule, `w 240–360`, `max_h 270`, `radius 10`, `layer1`, `elevate(floating)`):
   - `28pt` rows: `16pt` status/bot icon + subagent name (`UI_MED`) + truncated task label + tabular elapsed time (`"12s"`, `"1m 05s"`) that swaps on hover/focus into a `20×20` **Stop** button (`Delete`/`Backspace` also stops).
   - Clicking a subagent row opens its read-only child run inspection view.
3. **Child Session Status Bar** (when inspecting a subagent run or an isolated "Learn More" teaching session):
   - Replaces the full coding composer (or pins at bottom for read-only runs) with a quiet `32pt` single-line bar: status icon, elapsed time, subagent name, `provider / model`, and a right-aligned **`Main session [ESC]`** button.

---

## 5. Standardized Overlays: Dialogs, Popovers, Sheets, Toasts & Pill Sub-Tabs

| Component | `.or` Standard | Coderune Mapping |
| --- | --- | --- |
| **Dialogs** (`DialogSize`) | Strictly 4 presets: `Normal (480×368)`, `Tall (480×600)`, `Large (680×600)`, `XLarge (880×680)`, clamped to `(win_w - 32, win_h - 32)`. `Fit::{Fixed, Content, Anchored}` so filtering lists never bounces the top edge. | Replaces hardcoded `.h(560.0)` in `onboarding.rs` and ad-hoc widths in `projects::dialog`, model pickers, and skill installers. |
| **Popovers** | `layer1`, `elevate(floating)`, concentric radius (`MENU 6pt` / `LIST 12pt`), `0.12s` zero-bounce grow-from-trigger, instant close, sliding row highlight (`0.1s` spring). | Font pickers, model/agent/effort menus, subagent skill assignment pickers, `@` mention/skill pickers (`above("composer", 8.0)`). |
| **Bottom Sheets** | Narrow viewports `< 768pt`: `corners [16, 16, 0, 0]`, `bg_deep`, `elevate(overlay)`, `max_h min(75vh, win_h - 16)`, `32×4` drag handle. | Narrow-window model/agent/skill pickers and Question Dock overflow. |
| **Toasts** | Sonner-style stack (`w 320`, `right 32`, `bottom 48`, auto-lifts `8pt` above composer/dock), `radius 8`, `layer1`, `elevate(floating)`, optional action button + `20×20` dismiss. | Auto-compaction notices, skill install completion/failure, verification error notifications, retry actions. |
| **Pill Sub-Tabs** | Horizontal `role="tablist"` pill bar (`gap 6`, `28pt` height, `radius 6`, `layer2` selected fill, `120 ms` hover wash) from `.or/features/settings/src/pages/extensions.rs`. | **`Subagents | Skills`** tabs on the Subagents screen, and future Verification/Evidence sub-tabs. |

---

## 6. Architectural Discipline Borrowed from `.or`

1. **Explicit state machines over ad-hoc booleans:** Replace loose `(bool, Option<T>, Option<String>)` UI state clusters with dedicated enums (`OnboardingFlowState`, `QuestionReplyState`, `CompactionState`, `SkillInstallState`) that make invalid combinations unrepresentable.
2. **Pure screens, centralized actions:** No `apps/desktop/src/screens/*.rs` file may directly mutate fields on `CoderuneApp`; every press/input callback invokes a named method in `apps/desktop/src/app/actions/`.
3. **Headless snapshot coverage for every state:** Mirror `.or`'s story-driven `--snap` workflow by extending `apps/desktop/src/app/scenes.rs` and `scripts/verify-ui.sh` with dedicated scenes for every new dock state (classic question, multi-question progress, minimized, custom answer, composer-integrated, subagent capsule, subagents/skills tabs) in light, dark, and narrow viewports.
