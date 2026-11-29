//! Find and read `SKILL.md` folders without trusting their paths.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use walkdir::{DirEntry, WalkDir};

use crate::hash::compute_hash;
use crate::install::SkillError;

const MAX_MARKDOWN_BYTES: u64 = 1024 * 1024;
const MAX_DEPTH: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillFrontmatter {
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredSkill {
    pub folder: PathBuf,
    /// Path from the source root, for display and selection.
    pub relative: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub content_hash: String,
}

pub fn discover(root: &Path) -> Result<Vec<DiscoveredSkill>, SkillError> {
    let mut paths = WalkDir::new(root)
        .max_depth(MAX_DEPTH)
        .follow_links(false)
        .into_iter()
        .filter_entry(keep)
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file() && entry.file_name() == "SKILL.md")
        .map(|entry| entry.into_path())
        .collect::<Vec<_>>();
    paths.sort();

    let mut seen = BTreeSet::new();
    let mut skills = Vec::new();
    for path in paths {
        let Some(skill) = read_skill(root, &path)? else {
            continue;
        };
        if !seen.insert(skill.slug.clone()) {
            // The skills CLI keeps the first folder that declares a name.
            continue;
        }
        skills.push(skill);
    }
    Ok(skills)
}

fn keep(entry: &DirEntry) -> bool {
    if entry.depth() == 0 {
        return true;
    }
    let name = entry.file_name().to_string_lossy();
    if entry.file_type().is_dir() {
        !name.starts_with('.')
            && !matches!(
                name.as_ref(),
                "node_modules"
                    | "target"
                    | "dist"
                    | "build"
                    | "vendor"
                    | "__pycache__"
                    | "__pypackages__"
                    | ".staging"
                    | ".previous"
            )
    } else {
        true
    }
}

fn read_skill(root: &Path, path: &Path) -> Result<Option<DiscoveredSkill>, SkillError> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| SkillError::Io(format!("{}: {error}", path.display())))?;
    if metadata.len() > MAX_MARKDOWN_BYTES {
        return Ok(None);
    }
    let text = std::fs::read_to_string(path)
        .map_err(|error| SkillError::Io(format!("{}: {error}", path.display())))?;
    let frontmatter = parse_frontmatter(&text);
    let folder = path.parent().unwrap_or(root).to_path_buf();
    let fallback = folder
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("skill");
    let name = if frontmatter.name.trim().is_empty() {
        fallback.to_string()
    } else {
        frontmatter.name.trim().to_string()
    };
    let slug = slugify(&name);
    if slug.is_empty() {
        return Ok(None);
    }
    let relative = folder
        .strip_prefix(root)
        .unwrap_or(&folder)
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .collect::<Vec<_>>()
        .join("/");
    let content_hash = compute_hash(&folder)?;
    Ok(Some(DiscoveredSkill {
        folder,
        relative,
        name,
        slug,
        description: frontmatter.description.trim().to_string(),
        content_hash,
    }))
}

pub fn parse_frontmatter(text: &str) -> SkillFrontmatter {
    let mut name = String::new();
    let mut description = String::new();
    let mut lines = text.lines().peekable();
    if lines.next().is_none_or(|line| line.trim() != "---") {
        return SkillFrontmatter { name, description };
    }
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed == "---" || trimmed == "..." {
            break;
        }
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        let key = key.trim();
        if key != "name" && key != "description" {
            continue;
        }
        let value = value.trim();
        let value = if matches!(value, "|" | ">" | "|-" | ">-" | "|+" | ">+") {
            let folded = value.starts_with('>');
            let mut parts = Vec::new();
            while let Some(next) = lines.peek() {
                if !next.starts_with(' ') && !next.starts_with('\t') {
                    break;
                }
                parts.push(lines.next().unwrap_or_default().trim().to_string());
            }
            if folded {
                parts.join(" ")
            } else {
                parts.join("\n")
            }
        } else {
            unquote(value)
        };
        if key == "name" {
            name = value;
        } else {
            description = value;
        }
    }
    SkillFrontmatter { name, description }
}

fn unquote(value: &str) -> String {
    let value = value.split(" #").next().unwrap_or(value).trim();
    if value.len() >= 2
        && ((value.starts_with('"') && value.ends_with('"'))
            || (value.starts_with('\'') && value.ends_with('\'')))
    {
        value[1..value.len() - 1].to_string()
    } else {
        value.to_string()
    }
}

pub fn slugify(value: &str) -> String {
    let mut slug = String::new();
    let mut dash = false;
    for character in value.chars().flat_map(char::to_lowercase) {
        if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') {
            slug.push(character);
            dash = false;
        } else if !dash && !slug.is_empty() {
            slug.push('-');
            dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn reads_name_and_description_and_falls_back_to_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let skill = dir.path().join("skills").join("teach");
        fs::create_dir_all(&skill).unwrap();
        fs::write(
            skill.join("SKILL.md"),
            "---\nname: Teach\ndescription: Explain code.\n---\nBody\n",
        )
        .unwrap();
        let found = discover(dir.path()).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Teach");
        assert_eq!(found[0].slug, "teach");
        assert_eq!(found[0].description, "Explain code.");
    }

    #[test]
    fn keeps_the_first_folder_for_a_repeated_name() {
        let dir = tempfile::tempdir().unwrap();
        for folder in ["skills/a/tdd", "skills/b/tdd"] {
            let path = dir.path().join(folder);
            fs::create_dir_all(&path).unwrap();
            fs::write(path.join("SKILL.md"), "---\nname: tdd\n---\n").unwrap();
        }
        assert_eq!(discover(dir.path()).unwrap().len(), 1);
    }

    #[test]
    fn block_descriptions_are_supported() {
        let parsed = parse_frontmatter(
            "---\nname: demo\ndescription: >\n  first line\n  second line\n---\n",
        );
        assert_eq!(parsed.description, "first line second line");
    }
}
