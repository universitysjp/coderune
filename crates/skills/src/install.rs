//! Fetch a source, validate its skills, and install under application data.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use coderune_domain::{new_id, now_iso, InstalledSkill};
use walkdir::WalkDir;

use crate::command::SkillRequest;
use crate::discover::{discover, slugify, DiscoveredSkill};
use crate::hash::compute_hash;

const MAX_FILES: usize = 1000;
const MAX_TOTAL_BYTES: u64 = 25 * 1024 * 1024;
const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum SkillError {
    #[error("{0}")]
    InvalidCommand(String),
    #[error("unsupported skill source: {0}")]
    UnsupportedSource(String),
    #[error("git is not available: {0}")]
    GitUnavailable(String),
    #[error("could not fetch the skill source: {0}")]
    Fetch(String),
    #[error("the source contains no SKILL.md folders")]
    NoSkills,
    #[error("no skill named {0} in this source")]
    SkillNotFound(String),
    #[error("the skill folder is unsafe: {0}")]
    UnsafePath(String),
    #[error("the skill folder exceeds the install limit: {0}")]
    LimitExceeded(String),
    #[error("{0}")]
    Io(String),
}

impl From<std::io::Error> for SkillError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallReport {
    pub installed: Vec<InstalledSkill>,
    pub skipped_duplicates: Vec<String>,
}

struct Checkout {
    root: PathBuf,
    collection: String,
    commit: Option<String>,
    license: Option<String>,
}

/// Install every selected skill under `skills_root/<collection>/<slug>`.
/// Source clones and copies are staged under `skills_root/.staging`.
pub fn install(request: &SkillRequest, skills_root: &Path) -> Result<InstallReport, SkillError> {
    std::fs::create_dir_all(skills_root)?;
    let staging = skills_root.join(".staging").join(new_id());
    std::fs::create_dir_all(&staging)?;
    let result = install_into(request, skills_root, &staging);
    let _ = std::fs::remove_dir_all(&staging);
    result
}

fn install_into(
    request: &SkillRequest,
    skills_root: &Path,
    staging: &Path,
) -> Result<InstallReport, SkillError> {
    let checkout = checkout(request, staging)?;
    let discovered = discover(&checkout.root)?;
    if discovered.is_empty() {
        return Err(SkillError::NoSkills);
    }
    let selected = select(&discovered, &request.skills)?;
    let only_one = selected.len() == 1;
    let mut installed = Vec::new();
    let mut skipped_duplicates = Vec::new();
    let mut used = BTreeSet::new();

    for skill in &selected {
        let (name, slug) = match request.rename.as_deref() {
            Some(rename) if only_one => (rename.to_string(), slugify(rename)),
            Some(_) => {
                return Err(SkillError::InvalidCommand(
                    "--rename works with exactly one skill.".to_string(),
                ))
            }
            None => (skill.name.clone(), skill.slug.clone()),
        };
        if slug.is_empty() {
            return Err(SkillError::UnsafePath(if name.trim().is_empty() {
                skill.folder.display().to_string()
            } else {
                name
            }));
        }
        if !used.insert(slug.clone()) {
            skipped_duplicates.push(skill.name.clone());
            continue;
        }

        let relative = PathBuf::from(&checkout.collection).join(&slug);
        let target = skills_root.join(&relative);
        let staged = staging.join("install").join(&relative);
        copy_tree(&skill.folder, &staged)?;
        if name != skill.name {
            rewrite_name(&staged.join("SKILL.md"), &name)?;
        }
        let content_hash = compute_hash(&staged)?;

        if target.exists() {
            let previous = skills_root
                .join(".previous")
                .join(&checkout.collection)
                .join(&slug);
            if previous.exists() {
                std::fs::remove_dir_all(&previous)?;
            }
            if let Some(parent) = previous.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::rename(&target, previous)?;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::rename(&staged, &target)?;

        let now = now_iso();
        installed.push(InstalledSkill {
            id: format!("{}/{}", checkout.collection, slug),
            collection: checkout.collection.clone(),
            name,
            slug,
            description: skill.description.clone(),
            source: request.source.clone(),
            source_ref: request.reference.clone(),
            commit: checkout.commit.clone(),
            license: checkout.license.clone(),
            content_hash,
            path: relative
                .components()
                .filter_map(|component| component.as_os_str().to_str())
                .collect::<Vec<_>>()
                .join("/"),
            enabled_agents: if request.agents.iter().any(|agent| agent == "*") {
                Vec::new()
            } else {
                request.agents.clone()
            },
            installed_at: now.clone(),
            updated_at: now,
        });
    }

    Ok(InstallReport {
        installed,
        skipped_duplicates,
    })
}

/// Remove the installed folder and the retained previous revision.
pub fn remove(skills_root: &Path, skill: &InstalledSkill) -> Result<(), SkillError> {
    let relative = safe_relative(Path::new(&skill.path))?;
    if relative.as_os_str().is_empty() {
        return Err(SkillError::UnsafePath(skill.path.clone()));
    }
    let target = skills_root.join(&relative);
    if target.exists() {
        std::fs::remove_dir_all(target)?;
    }
    let previous_relative = safe_relative(&Path::new(&skill.collection).join(&skill.slug))?;
    let previous = skills_root.join(".previous").join(previous_relative);
    if previous.exists() {
        std::fs::remove_dir_all(previous)?;
    }
    Ok(())
}

fn select<'a>(
    skills: &'a [DiscoveredSkill],
    requested: &[String],
) -> Result<Vec<&'a DiscoveredSkill>, SkillError> {
    if requested.is_empty() {
        return Ok(skills.iter().collect());
    }
    let mut selected = Vec::new();
    for name in requested {
        let wanted = name.trim().to_lowercase();
        let found = skills.iter().find(|skill| {
            skill.name.to_lowercase() == wanted
                || skill.slug == wanted
                || skill
                    .folder
                    .file_name()
                    .is_some_and(|folder| folder.to_string_lossy().to_lowercase() == wanted)
        });
        let found = found.ok_or_else(|| SkillError::SkillNotFound(name.clone()))?;
        if !selected
            .iter()
            .any(|skill: &&DiscoveredSkill| skill.slug == found.slug)
        {
            selected.push(found);
        }
    }
    Ok(selected)
}

fn checkout(request: &SkillRequest, staging: &Path) -> Result<Checkout, SkillError> {
    let source = request.source.trim();
    if let Ok(path) = std::fs::canonicalize(source) {
        if !path.is_dir() {
            return Err(SkillError::UnsupportedSource(source.to_string()));
        }
        let collection = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(slugify)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "local".to_string());
        return Ok(Checkout {
            root: apply_subpath(&path, request.subpath.as_deref())?,
            collection,
            commit: None,
            license: read_license(&path),
        });
    }

    let (url, collection) = git_url(source)?;
    let clone = staging.join("source");
    std::fs::create_dir_all(&clone)?;
    let commit = clone_repository(&url, request.reference.as_deref(), &clone)?;
    let root = apply_subpath(&clone, request.subpath.as_deref())?;
    Ok(Checkout {
        root: root.clone(),
        collection,
        commit,
        license: read_license(&root).or_else(|| read_license(&clone)),
    })
}

fn git_url(source: &str) -> Result<(String, String), SkillError> {
    let (url, collection) = if source.starts_with("git@")
        || source.starts_with("ssh://")
        || source.starts_with("http://")
        || source.starts_with("https://")
        || source.starts_with("file://")
    {
        let tail = source.trim_end_matches(".git");
        let collection = tail
            .split(['/', ':'])
            .filter(|part| !part.is_empty() && *part != "https" && *part != "http")
            .collect::<Vec<_>>();
        let collection = collection
            .iter()
            .position(|part| part.ends_with("github.com") || part.ends_with("gitlab.com"))
            .and_then(|index| collection.get(index + 1).copied())
            .or_else(|| collection.last().copied())
            .map(slugify)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "imported".to_string());
        (source.to_string(), collection)
    } else if source.split('/').count() == 2
        && source
            .split('/')
            .all(|part| !part.is_empty() && !part.contains(':'))
    {
        let owner = source.split('/').next().unwrap_or("imported");
        (format!("https://github.com/{source}.git"), slugify(owner))
    } else {
        return Err(SkillError::UnsupportedSource(source.to_string()));
    };
    Ok((url, collection))
}

fn clone_repository(
    url: &str,
    reference: Option<&str>,
    destination: &Path,
) -> Result<Option<String>, SkillError> {
    let run = |args: &[&str], cwd: Option<&Path>| -> Result<(), SkillError> {
        let mut command = Command::new("git");
        command.args(args);
        command.env("GIT_TERMINAL_PROMPT", "0");
        if let Some(cwd) = cwd {
            command.current_dir(cwd);
        }
        let output = command.output().map_err(|error| {
            SkillError::GitUnavailable(format!("{error}. Install Git and try again."))
        })?;
        if output.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(SkillError::Fetch(stderr.trim().to_string()))
        }
    };

    let pinned = reference.is_some_and(is_commit);
    if pinned {
        run(&["init", "--quiet"], Some(destination))?;
        run(&["remote", "add", "origin", url], Some(destination))?;
        let reference = reference.unwrap_or_default();
        run(
            &["fetch", "--quiet", "--depth", "1", "origin", reference],
            Some(destination),
        )?;
        run(
            &["checkout", "--quiet", "--detach", "FETCH_HEAD"],
            Some(destination),
        )?;
    } else {
        let mut args = vec!["clone", "--quiet", "--depth", "1"];
        if let Some(reference) = reference {
            args.push("--branch");
            args.push(reference);
        }
        args.push(url);
        let destination = destination.to_string_lossy().to_string();
        args.push(&destination);
        run(&args, None)?;
    }

    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(destination)
        .output()
        .map_err(|error| SkillError::GitUnavailable(error.to_string()))?;
    Ok(output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|commit| !commit.is_empty()))
}

fn is_commit(value: &str) -> bool {
    (7..=40).contains(&value.len()) && value.chars().all(|character| character.is_ascii_hexdigit())
}

fn apply_subpath(root: &Path, subpath: Option<&str>) -> Result<PathBuf, SkillError> {
    let Some(subpath) = subpath else {
        return Ok(root.to_path_buf());
    };
    let relative = safe_relative(Path::new(subpath))?;
    let path = root.join(relative);
    if !path.is_dir() {
        return Err(SkillError::UnsupportedSource(format!(
            "{} is not a folder in this source",
            subpath
        )));
    }
    Ok(path)
}

fn safe_relative(path: &Path) -> Result<PathBuf, SkillError> {
    let mut safe = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => safe.push(part),
            Component::CurDir => {}
            _ => {
                return Err(SkillError::UnsafePath(path.display().to_string()));
            }
        }
    }
    Ok(safe)
}

fn copy_tree(source: &Path, destination: &Path) -> Result<(), SkillError> {
    let mut files = 0usize;
    let mut bytes = 0u64;
    for entry in WalkDir::new(source)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            if entry.depth() == 0 || !entry.file_type().is_dir() {
                return true;
            }
            let name = entry.file_name().to_string_lossy();
            !name.starts_with('.')
                && !matches!(
                    name.as_ref(),
                    "node_modules" | "target" | "__pycache__" | "__pypackages__"
                )
        })
        .filter_map(Result::ok)
    {
        let relative = entry.path().strip_prefix(source).unwrap_or(entry.path());
        if relative.as_os_str().is_empty() {
            continue;
        }
        let target = destination.join(relative);
        let file_type = entry.file_type();
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            std::fs::create_dir_all(&target)?;
            continue;
        }
        if entry.file_name() == "metadata.json" {
            continue;
        }
        let metadata = entry
            .metadata()
            .map_err(|error| SkillError::Io(error.to_string()))?;
        if metadata.len() > MAX_FILE_BYTES {
            return Err(SkillError::LimitExceeded(format!(
                "{} is larger than {} MiB",
                relative.display(),
                MAX_FILE_BYTES / 1024 / 1024
            )));
        }
        files += 1;
        bytes = bytes.saturating_add(metadata.len());
        if files > MAX_FILES || bytes > MAX_TOTAL_BYTES {
            return Err(SkillError::LimitExceeded(
                "the skill has too many files or is too large".to_string(),
            ));
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::copy(entry.path(), &target)?;
    }
    Ok(())
}

fn rewrite_name(path: &Path, name: &str) -> Result<(), SkillError> {
    let text = std::fs::read_to_string(path)?;
    let mut lines = text.lines();
    let Some(first) = lines.next() else {
        return Ok(());
    };
    if first.trim() != "---" {
        return Ok(());
    }
    let mut output = vec![first.to_string()];
    let mut replaced = false;
    for line in lines {
        if !replaced && line.trim_start().starts_with("name:") {
            output.push(format!("name: {name:?}"));
            replaced = true;
        } else {
            output.push(line.to_string());
        }
    }
    if !replaced {
        output.insert(1, format!("name: {name:?}"));
    }
    let mut rewritten = output.join("\n");
    if text.ends_with('\n') {
        rewritten.push('\n');
    }
    std::fs::write(path, rewritten)?;
    Ok(())
}

fn read_license(root: &Path) -> Option<String> {
    for name in [
        "LICENSE",
        "LICENSE.md",
        "LICENSE.txt",
        "COPYING",
        "COPYING.md",
    ] {
        let path = root.join(name);
        if let Ok(text) = std::fs::read_to_string(&path) {
            let first = text.lines().find(|line| !line.trim().is_empty())?;
            let first = first.trim();
            if !first.is_empty() {
                return Some(format!("{first} ({name})"));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::parse_install_command;

    fn source() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for skill in ["tdd", "teach"] {
            let path = dir.path().join("skills").join(skill);
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(
                path.join("SKILL.md"),
                format!("---\nname: {skill}\ndescription: {skill} helper\n---\nBody\n"),
            )
            .unwrap();
            std::fs::write(path.join("notes.md"), "# Notes\n").unwrap();
        }
        dir
    }

    #[test]
    fn installs_selected_skills_into_a_collection() {
        let source = source();
        let target = tempfile::tempdir().unwrap();
        let command = format!("npx skills add {} --skill tdd", source.path().display());
        let request = parse_install_command(&command).unwrap();
        let report = install(&request, target.path()).unwrap();
        assert_eq!(report.installed.len(), 1);
        let skill = &report.installed[0];
        assert!(!skill.collection.is_empty());
        assert_eq!(skill.slug, "tdd");
        assert!(target.path().join(&skill.path).join("SKILL.md").is_file());
        assert_eq!(
            skill.content_hash,
            compute_hash(&target.path().join(&skill.path)).unwrap()
        );
    }

    #[test]
    fn a_reinstall_keeps_the_previous_revision() {
        let source = source();
        let target = tempfile::tempdir().unwrap();
        let request =
            parse_install_command(&format!("npx skills add {}", source.path().display())).unwrap();
        let first = install(&request, target.path()).unwrap();
        let skill = &first.installed[0];
        let path = source.path().join("skills/tdd/SKILL.md");
        std::fs::write(&path, "---\nname: tdd\ndescription: changed\n---\nNew\n").unwrap();
        install(&request, target.path()).unwrap();
        assert!(target
            .path()
            .join(".previous")
            .join(&skill.collection)
            .join(&skill.slug)
            .join("SKILL.md")
            .is_file());
        let current =
            std::fs::read_to_string(target.path().join(&skill.path).join("SKILL.md")).unwrap();
        assert!(current.contains("changed"));
    }

    #[test]
    fn a_git_source_records_its_commit() {
        if Command::new("git").arg("--version").output().is_err() {
            return;
        }
        let repo = tempfile::tempdir().unwrap();
        let folder = repo.path().join("skills").join("tdd");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("SKILL.md"),
            "---\nname: tdd\ndescription: Git source.\n---\nBody\n",
        )
        .unwrap();
        for args in [
            vec!["init", "--quiet"],
            vec!["add", "."],
            vec![
                "-c",
                "user.name=Coderune",
                "-c",
                "user.email=test@example.com",
                "commit",
                "--quiet",
                "-m",
                "fixture",
            ],
        ] {
            assert!(Command::new("git")
                .args(args)
                .current_dir(repo.path())
                .status()
                .unwrap()
                .success());
        }

        let target = tempfile::tempdir().unwrap();
        let request = parse_install_command(&format!(
            "npx skills add file://{} --skill tdd",
            repo.path().display()
        ))
        .unwrap();
        let report = install(&request, target.path()).unwrap();
        assert!(report.installed[0]
            .commit
            .as_deref()
            .is_some_and(|commit| commit.len() >= 7));
    }

    #[test]
    fn selected_agents_are_carried_into_the_install() {
        let source = source();
        let target = tempfile::tempdir().unwrap();
        let request = parse_install_command(&format!(
            "npx skills add {} --skill tdd -a claude-code -a opencode",
            source.path().display()
        ))
        .unwrap();
        let report = install(&request, target.path()).unwrap();
        assert_eq!(
            report.installed[0].enabled_agents,
            ["claude-code", "opencode"]
        );
    }

    #[test]
    fn rename_updates_the_folder_and_frontmatter() {
        let source = source();
        let target = tempfile::tempdir().unwrap();
        let request = parse_install_command(&format!(
            "npx skills add {} --skill tdd --rename test-driven",
            source.path().display()
        ))
        .unwrap();
        let report = install(&request, target.path()).unwrap();
        assert_eq!(report.installed[0].slug, "test-driven");
        let text = std::fs::read_to_string(
            target
                .path()
                .join(&report.installed[0].path)
                .join("SKILL.md"),
        )
        .unwrap();
        assert!(text.contains("name: \"test-driven\""));
    }
}
