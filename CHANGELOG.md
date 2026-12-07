# Changelog

All notable changes to Coderune are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and Coderune uses semantic versioning aligned with the Cargo workspace version in `Cargo.toml`.

## [Unreleased]

## [0.3.33] - 2026-12-07

### Added

- Subagent-first architecture blueprint ([docs/architecture/subagent-first-architecture.md](docs/architecture/subagent-first-architecture.md)), `.or` UI alignment specification ([docs/architecture/or-ui-alignment-spec.md](docs/architecture/or-ui-alignment-spec.md)), and incremental implementation roadmap ([docs/architecture/implementation-roadmap.md](docs/architecture/implementation-roadmap.md)).
- Architecture Decision Records `0011`–`0014` covering hidden developer onboarding and project onboarding subagents, the Context Engine with 85% auto-compaction and standalone Capture retirement, gap-triggered teaching with `.or`-aligned Question Dock UI, and moving Skills into a tab inside Subagents with editable defaults.
- Updated `GLOSSARY.md` with `Project onboarding`, `System subagent`, `Subagent skill assignment`, `Context engine`, `Context compaction`, `Knowledge gap`, and `Question dock`.
- `.or`-aligned horizontal pill sub-tabs (`Subagents | Skills`) on the Subagents screen, displaying built-in specialist subagents with animated bot avatars alongside the application-owned skill library.
- Application-owned Rust skill installer (`crates/skills`) and SQLite persistence for installed skills (`crates/storage`).
- Two-pane workspace frame (`crates/ui`), embedded Phosphor Regular icon set, Settings view, Sidebar/Top-Bar navigation modes, and resizable Chat side panel.
- Quick Settings gear button in the sidebar footer and Profile button in Top-Bar navigation mode.

### Changed

- Moved Skills management out of Settings into the `Skills` tab inside `Subagents` (`ADR 0014`) and aligned the Settings coding-agents section label to `Agents` (`GLOSSARY.md`).
- Retired the standalone `Capture` destination from primary sidebar and top-bar navigation (`ADR 0012`); captures remain reachable from Home and Project Settings while the Context Engine is built.
- Unified legacy `rows_card` styling (`20pt` inset, `1px` border, `radius.md`) with `settings_card` across workspace screens and trimmed duplicate context rows on Home.

### Fixed

- Fixed misplaced top hairline dividers in `crates/ui` `settings_card` (dividers now render strictly between rows).
- Fixed Settings navigation trap where clicking sidebar links, chats, or Settings › Projects failed to leave Settings, and fixed sidebar active-row highlight bleed while Settings was open.
- Fixed Chat side panel border placement (moved to the left seam) and included developer CVs alongside project SRS documents in the Documents tab.
- Fixed nested `Formats`/`Notes` fields in Profile › Preferences, missing `Save draft` action in Profile while onboarding is pending, chip wrapping on Documents, duplicate keys in Settings › Notifications, `settings-fonts` headless scene target, and onboarding dialog scroll-viewport height clamping.
- Marked already-installed catalog skills as `Installed` and routed Skills folder-open errors to workspace alerts.

## [0.3.32] - 2026-11-26

### Added

- Native project chat markdown rendering with selectable text, clickable links, and copyable code blocks.
- Pagination for long project chats starting from the newest turns, live working status indicators, and sidebar chat archiving.

### Fixed

- Aligned chat prompt bubbles on the right and agent replies on the left.

## [0.3.31] - 2026-11-26

### Fixed

- Passed the downloaded update package path directly to the in-place desktop updater.
- Restricted automated release tagging to manual `Cargo.toml` workspace version bumps.

## [0.3.30] - 2026-11-26

### Added

- Desktop release pipeline refinements for macOS, Linux, and Windows packages.

## [0.3.29] - 2026-11-25

### Added

- Coding-agent CLI version detection and available update checks in Settings.

## [0.3.28] - 2026-11-25

### Added

- Native project chats integrated directly into the desktop workspace with structured provider session adapters (`crates/agents`).
