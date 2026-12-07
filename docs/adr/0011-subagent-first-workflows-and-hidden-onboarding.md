# Subagent-first onboarding and hidden system subagents

Status: accepted

Developer onboarding and project onboarding are driven by specialist subagents rather than static multi-field form dialogs. Users answer interactive subagent questions and can attach source files such as CVs, resumes, SRS documents, and architecture notes; the subagent derives structured profile or project context components for review and saves both the uploaded source files and the derived records locally.

The developer onboarding subagent is a **system subagent** and is hidden from the **Subagents** workspace view. Developer onboarding is a one-time bootstrapping flow rather than a recurring project specialist, so listing it alongside reusable workspace specialists adds clutter and risks misconfiguration. Project onboarding uses a dedicated specialist subagent, and users can toggle between the subagent-led flow and direct field editing when no coding agent is connected or when quick manual edits are preferred.

## Considered Options

- **Static form dialogs with optional document extraction (previous design)**: Required users to manually transcribe CVs and SRS documents into rigid fields and kept document import isolated on a separate screen.
- **Subagent-only without fallback**: Blocked first-run usage when a developer had not yet connected or signed in to a coding agent.

## Consequences

- `GLOSSARY.md` distinguishes **Developer onboarding** from **Project onboarding** and introduces **System subagent** visibility.
- Uploaded CV and SRS files are stored locally with provenance alongside the derived profile/project records, preserving local extraction, size limits, and review-before-save consent from [data-collection-design.md](../data-collection-design.md).
- Existing static onboarding and new-project dialogs remain the fallback toggle until the onboarding subagent runtime lands.

Related: [Defined subagents with inherited model defaults](./0004-task-subagents-and-model-assignments.md), [Subagent-first architecture](../architecture/subagent-first-architecture.md).
