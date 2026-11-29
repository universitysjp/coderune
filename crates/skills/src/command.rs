//! Parse the command a developer copies from skills.sh.

use crate::install::SkillError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillRequest {
    /// A GitHub shorthand, Git URL, or local folder.
    pub source: String,
    /// A branch, tag, or commit recorded for provenance.
    pub reference: Option<String>,
    /// A folder inside the repository, from a GitHub tree URL.
    pub subpath: Option<String>,
    /// Skill names selected with `--skill`. Empty means every skill.
    pub skills: Vec<String>,
    /// `--rename` for a single selected skill.
    pub rename: Option<String>,
    /// Agent ids from `-a`, used only to preselect enablement.
    pub agents: Vec<String>,
}

impl SkillRequest {
    pub fn for_catalog(source: &str, skill: &str) -> Self {
        Self {
            source: source.to_string(),
            reference: None,
            subpath: None,
            skills: vec![skill.to_string()],
            rename: None,
            agents: Vec::new(),
        }
    }
}

/// Accept the command as pasted, including `npx skills add`, `skills add`, or
/// just `add`. Never runs a shell or the Node CLI.
pub fn parse_install_command(input: &str) -> Result<SkillRequest, SkillError> {
    let mut tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err(SkillError::InvalidCommand(
            "Paste a command such as `npx skills add owner/repo --skill name`.".to_string(),
        ));
    }
    while tokens
        .first()
        .is_some_and(|token| matches!(token.as_str(), "npx" | "bunx" | "pnpm" | "dlx" | "skills"))
    {
        tokens.remove(0);
    }
    if tokens
        .first()
        .is_some_and(|token| matches!(token.as_str(), "add" | "install" | "i"))
    {
        tokens.remove(0);
    } else {
        return Err(SkillError::InvalidCommand(
            "Use an install command: `npx skills add owner/repo --skill name`.".to_string(),
        ));
    }

    let mut source = None;
    let mut reference = None;
    let mut skills = Vec::new();
    let mut rename = None;
    let mut agents = Vec::new();
    let mut index = 0;

    while index < tokens.len() {
        let token = &tokens[index];
        match token.as_str() {
            "--skill" | "-s" => {
                let value = tokens.get(index + 1).ok_or_else(|| {
                    SkillError::InvalidCommand("--skill needs a skill name.".to_string())
                })?;
                if value.starts_with('-') {
                    return Err(SkillError::InvalidCommand(
                        "--skill needs a skill name.".to_string(),
                    ));
                }
                skills.push(value.clone());
                index += 2;
            }
            "--agent" | "-a" => {
                index += 1;
                let start = index;
                while index < tokens.len() && !tokens[index].starts_with('-') {
                    agents.push(tokens[index].clone());
                    index += 1;
                }
                if index == start {
                    return Err(SkillError::InvalidCommand(
                        "--agent needs an agent id.".to_string(),
                    ));
                }
            }
            "--rename" => {
                rename = Some(
                    tokens
                        .get(index + 1)
                        .ok_or_else(|| {
                            SkillError::InvalidCommand("--rename needs a name.".to_string())
                        })?
                        .clone(),
                );
                index += 2;
            }
            "--ref" => {
                reference = Some(
                    tokens
                        .get(index + 1)
                        .ok_or_else(|| {
                            SkillError::InvalidCommand("--ref needs a branch or tag.".to_string())
                        })?
                        .clone(),
                );
                index += 2;
            }
            "--global" | "-g" | "--yes" | "-y" | "--copy" | "--all" => {
                // These change where the Node CLI writes or how it confirms.
                // Coderune always writes to its own data folder.
                index += 1;
            }
            "--list" | "-l" => {
                return Err(SkillError::InvalidCommand(
                    "Use the Popular skills list instead of --list, then install the one you want."
                        .to_string(),
                ));
            }
            value if value.starts_with('-') => {
                return Err(SkillError::InvalidCommand(format!(
                    "Unsupported option `{value}`."
                )));
            }
            value => {
                if source.is_some() {
                    return Err(SkillError::InvalidCommand(format!(
                        "Unexpected argument `{value}`."
                    )));
                }
                source = Some(value.to_string());
                index += 1;
            }
        }
    }

    let mut source = source.ok_or_else(|| {
        SkillError::InvalidCommand("The command does not name a skill source.".to_string())
    })?;
    let mut subpath = None;

    if let Some((base, suffix)) = split_reference_or_skill(&source) {
        source = base;
        if looks_like_ref(&suffix) {
            reference.get_or_insert(suffix);
        } else if skills.is_empty() {
            skills.push(suffix);
        } else {
            return Err(SkillError::InvalidCommand(format!(
                "Both `{suffix}` and --skill select a skill."
            )));
        }
    }

    if let Some((repo, reference_part, path)) = parse_github_tree_url(&source) {
        source = repo;
        reference.get_or_insert(reference_part);
        if !path.is_empty() {
            subpath = Some(path);
        }
    }

    if source.trim().is_empty() {
        return Err(SkillError::InvalidCommand(
            "The command does not name a skill source.".to_string(),
        ));
    }

    if skills.iter().any(|skill| skill == "*") {
        skills.clear();
    }
    if rename.is_some() && skills.len() != 1 {
        return Err(SkillError::InvalidCommand(
            "--rename works with exactly one --skill.".to_string(),
        ));
    }

    Ok(SkillRequest {
        source,
        reference,
        subpath,
        skills,
        rename,
        agents,
    })
}

fn split_reference_or_skill(source: &str) -> Option<(String, String)> {
    let (base, suffix) = source.rsplit_once('@')?;
    if base.is_empty() || suffix.is_empty() || base.contains("://") || !base.contains('/') {
        return None;
    }
    Some((base.to_string(), suffix.to_string()))
}

fn looks_like_ref(value: &str) -> bool {
    let hex = value.chars().all(|character| character.is_ascii_hexdigit());
    matches!(
        value,
        "main" | "master" | "HEAD" | "trunk" | "develop" | "development" | "dev" | "stable"
    ) || value.contains('/')
        || (hex && value.len() >= 7)
        || value.starts_with('v')
            && value[1..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_digit())
        || (value.contains('.')
            && value
                .chars()
                .all(|character| character.is_ascii_digit() || character == '.'))
}

/// `https://github.com/owner/repo/tree/<ref>/<path>` becomes repository, ref,
/// and path. Non-tree URLs return `None`.
fn parse_github_tree_url(source: &str) -> Option<(String, String, String)> {
    let rest = source
        .strip_prefix("https://github.com/")
        .or_else(|| source.strip_prefix("http://github.com/"))?;
    let mut parts = rest.splitn(5, '/');
    let owner = parts.next()?.to_string();
    let repo = parts.next()?.to_string();
    if parts.next()? != "tree" {
        return None;
    }
    let reference = parts.next()?.to_string();
    let path = parts.next().unwrap_or_default().to_string();
    Some((format!("{owner}/{repo}"), reference, path))
}

fn tokenize(input: &str) -> Result<Vec<String>, SkillError> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    for character in input.chars() {
        match character {
            '"' | '\'' => {
                if quote == Some(character) {
                    quote = None;
                } else if quote.is_none() {
                    quote = Some(character);
                } else {
                    current.push(character);
                }
            }
            character if character.is_whitespace() && quote.is_none() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            character => current.push(character),
        }
    }
    if quote.is_some() {
        return Err(SkillError::InvalidCommand(
            "The command has an unclosed quote.".to_string(),
        ));
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_npx_add_with_one_skill() {
        let request =
            parse_install_command("npx skills add mattpocock/skills --skill tdd -a claude-code")
                .unwrap();
        assert_eq!(request.source, "mattpocock/skills");
        assert_eq!(request.skills, ["tdd"]);
        assert_eq!(request.agents, ["claude-code"]);
    }

    #[test]
    fn reads_a_github_tree_and_a_pinned_ref() {
        let request = parse_install_command(
            "npx skills add https://github.com/vercel-labs/agent-skills/tree/v1.2.3/skills/web-design",
        )
        .unwrap();
        assert_eq!(request.source, "vercel-labs/agent-skills");
        assert_eq!(request.reference.as_deref(), Some("v1.2.3"));
        assert_eq!(request.subpath.as_deref(), Some("skills/web-design"));

        let request =
            parse_install_command("npx skills add mattpocock/skills@0123456789 --skill tdd")
                .unwrap();
        assert_eq!(request.source, "mattpocock/skills");
        assert_eq!(request.reference.as_deref(), Some("0123456789"));

        let request = parse_install_command("npx skills add owner/repo@main").unwrap();
        assert_eq!(request.reference.as_deref(), Some("main"));
        assert!(request.skills.is_empty());
    }

    #[test]
    fn windows_paths_keep_their_backslashes() {
        let request = parse_install_command(r"npx skills add C:\skills\tdd").unwrap();
        assert_eq!(request.source, r"C:\skills\tdd");
    }

    #[test]
    fn star_selects_every_skill() {
        let request = parse_install_command("npx skills add owner/repo --skill '*'").unwrap();
        assert!(request.skills.is_empty());
    }

    #[test]
    fn rejects_unknown_options_and_missing_sources() {
        assert!(parse_install_command("npx skills add owner/repo --wat").is_err());
        assert!(parse_install_command("npx skills add").is_err());
        assert!(parse_install_command("npx skills list").is_err());
    }
}
