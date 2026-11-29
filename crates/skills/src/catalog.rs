//! The small, curated directory shown in Settings.
//!
//! skills.sh's catalog API requires a Vercel OIDC token, so a native desktop app
//! cannot call it. The shipped list stays short and is regenerated deliberately;
//! installation still resolves the source repository itself.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogEntry {
    pub id: &'static str,
    pub source: &'static str,
    pub skill: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const CATALOG: &[CatalogEntry] = &[
    CatalogEntry {
        id: "mattpocock-tdd",
        source: "mattpocock/skills",
        skill: "tdd",
        name: "Test-driven development",
        description: "Red, green, refactor with tight feedback loops.",
    },
    CatalogEntry {
        id: "mattpocock-code-review",
        source: "mattpocock/skills",
        skill: "code-review",
        name: "Code review",
        description: "Review a diff for standards and for the originating spec.",
    },
    CatalogEntry {
        id: "mattpocock-diagnosing-bugs",
        source: "mattpocock/skills",
        skill: "diagnosing-bugs",
        name: "Diagnosing bugs",
        description: "Reproduce, minimise, hypothesise, instrument, and verify.",
    },
    CatalogEntry {
        id: "mattpocock-grill-me",
        source: "mattpocock/skills",
        skill: "grill-me",
        name: "Grill me",
        description: "Pressure-test an idea before any code is written.",
    },
    CatalogEntry {
        id: "mattpocock-teach",
        source: "mattpocock/skills",
        skill: "teach",
        name: "Teach",
        description: "Explain a concept using the files and workflow in front of you.",
    },
    CatalogEntry {
        id: "mattpocock-domain-modeling",
        source: "mattpocock/skills",
        skill: "domain-modeling",
        name: "Domain modelling",
        description: "Keep code, tests, and glossary aligned on one vocabulary.",
    },
    CatalogEntry {
        id: "vercel-web-design",
        source: "vercel-labs/agent-skills",
        skill: "web-design-guidelines",
        name: "Web design guidelines",
        description: "Apply practical interface and layout rules to a web UI.",
    },
    CatalogEntry {
        id: "vercel-react",
        source: "vercel-labs/agent-skills",
        skill: "vercel-react-best-practices",
        name: "React best practices",
        description: "Review React code against Vercel's current guidance.",
    },
    CatalogEntry {
        id: "anthropic-frontend-design",
        source: "anthropics/skills",
        skill: "frontend-design",
        name: "Frontend design",
        description: "Shape a distinctive interface instead of a template.",
    },
    CatalogEntry {
        id: "anthropic-skill-creator",
        source: "anthropics/skills",
        skill: "skill-creator",
        name: "Skill creator",
        description: "Write and structure a new agent skill.",
    },
    CatalogEntry {
        id: "supabase-postgres",
        source: "supabase/agent-skills",
        skill: "supabase-postgres-best-practices",
        name: "Postgres best practices",
        description: "Schema, query, and security patterns for Postgres.",
    },
    CatalogEntry {
        id: "apollo-rust",
        source: "apollographql/skills",
        skill: "rust-best-practices",
        name: "Rust best practices",
        description: "Idiomatic ownership, errors, and API design in Rust.",
    },
];
