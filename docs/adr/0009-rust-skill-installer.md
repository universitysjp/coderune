# Application-owned skill installation in Rust

Coderune installs agent skills in a Rust crate, not through a shipped TypeScript package or by running `npx skills` at runtime. The native desktop has no Node runtime, and the Node CLI writes into the current project or the user's global agent directories. Coderune instead parses the pasted `npx skills add` command, fetches the source, validates each folder, and installs it under `<data>/skills/<collection>/<slug>` with temporary staging under `<data>/skills/.staging`.

The `npx skills` command remains the supported input format and the reference for source syntax, discovery, and the content hash. The installer uses the same `computedHash` algorithm so a copied skill can be compared with `skills-lock.json`. Fetching uses the developer's configured `git` credentials; the Node CLI is never spawned.

The skills.sh catalog API requires a Vercel OIDC token, so the native app cannot list the live directory. Settings ships a short curated catalog and accepts any `owner/repo` or Git source URL. Installing from the catalog resolves the repository directly.

Installed folders carry collection, source, ref, commit, license, and content-hash provenance. Reinstalling keeps the previous folder under `.previous`, and agent enablement is stored with the installed skill so an update preserves the developer's choices. Skill files are never written into a project repository.
