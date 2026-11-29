//! The content hash used by `skills-lock.json`.
//!
//! It covers the files the installer copies: paths are UTF-8 and sorted by
//! their bytes, CRLF becomes LF in text files, and each entry contributes
//! `path\0length\0contents`.

use std::path::Path;

use sha2::{Digest, Sha256};

use crate::install::SkillError;

const SKIPPED_DIRS: [&str; 5] = [
    ".git",
    "__pycache__",
    "__pypackages__",
    ".staging",
    ".previous",
];

pub fn compute_hash(dir: &Path) -> Result<String, SkillError> {
    let mut files = Vec::new();
    collect(dir, dir, &mut files)?;
    files.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));

    let mut hasher = Sha256::new();
    for (path, contents) in files {
        hasher.update(path.as_bytes());
        hasher.update([0]);
        hasher.update(contents.len().to_string().as_bytes());
        hasher.update([0]);
        hasher.update(contents);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn collect(root: &Path, dir: &Path, files: &mut Vec<(String, Vec<u8>)>) -> Result<(), SkillError> {
    let mut entries = std::fs::read_dir(dir)
        .map_err(|error| SkillError::Io(format!("{}: {error}", dir.display())))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| SkillError::Io(error.to_string()))?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| SkillError::Io(format!("{}: {error}", path.display())))?;
        if file_type.is_symlink() {
            continue;
        }
        let name = entry.file_name();
        if file_type.is_dir() {
            if SKIPPED_DIRS.iter().any(|skipped| name == *skipped) {
                continue;
            }
            collect(root, &path, files)?;
            continue;
        }
        if !file_type.is_file() || name == "metadata.json" {
            continue;
        }
        let mut contents = std::fs::read(&path)
            .map_err(|error| SkillError::Io(format!("{}: {error}", path.display())))?;
        if !contents.contains(&0) {
            contents = normalize_crlf(contents);
        }
        files.push((relative_path(root, &path), contents));
    }
    Ok(())
}

fn relative_path(root: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .collect::<Vec<_>>()
        .join("/")
}

fn normalize_crlf(contents: Vec<u8>) -> Vec<u8> {
    let mut normalized = Vec::with_capacity(contents.len());
    let mut index = 0;
    while index < contents.len() {
        if contents[index] == b'\r' && contents.get(index + 1).copied() == Some(b'\n') {
            normalized.push(b'\n');
            index += 2;
        } else {
            normalized.push(contents[index]);
            index += 1;
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(root: &Path, name: &str, contents: &[u8]) {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    #[test]
    fn matches_the_published_vectors() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            compute_hash(dir.path()).unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );

        write(dir.path(), "SKILL.md", b"# hi\n");
        assert_eq!(
            compute_hash(dir.path()).unwrap(),
            "93c36952d8843b33e68ae970ebabcc03e1687c9bb0dd1ecaf357060318952f55"
        );

        write(dir.path(), "SKILL.md", b"a\n");
        write(dir.path(), "docs/b.md", b"b\n");
        assert_eq!(
            compute_hash(dir.path()).unwrap(),
            "b22c4d22aa319d2924312fa18fcbfedc88fa89c74dbd8f298c683e1caf7b7f24"
        );
    }

    #[test]
    fn normalises_crlf_and_skips_installer_metadata() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path(), "SKILL.md", b"a\r\n");
        write(dir.path(), "metadata.json", b"ignored");
        let hashed = compute_hash(dir.path()).unwrap();
        write(dir.path(), "SKILL.md", b"a\n");
        assert_eq!(hashed, compute_hash(dir.path()).unwrap());
    }
}
