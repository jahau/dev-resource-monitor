//! Finds the project a process works in, from its working directory.

use std::path::Path;

/// Files and folders that mark the top of a project.
const MARKERS: &[&str] = &[
    ".git",
    "package.json",
    "Cargo.toml",
    "pyproject.toml",
    "go.mod",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "composer.json",
    "Gemfile",
    "docker-compose.yml",
    "compose.yaml",
];

const MAX_LEVELS: usize = 12;

/// The name of the closest project folder at or above `directory`. The path itself is not kept.
///
/// The home folder is not a project, even when it is under version control.
pub fn find(directory: &Path, home: Option<&Path>) -> Option<String> {
    directory
        .ancestors()
        .take(MAX_LEVELS)
        .take_while(|d| Some(*d) != home)
        .find(|d| MARKERS.iter().any(|m| d.join(m).exists()))
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn the_closest_project_folder_is_used() {
        let root = std::env::temp_dir().join(format!("drm-project-{}", std::process::id()));
        let nested = root.join("shop/packages/web/src");
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir_all(root.join("empty")).unwrap();
        fs::write(root.join("shop/package.json"), "{}").unwrap();
        fs::write(root.join("shop/packages/web/package.json"), "{}").unwrap();
        fs::write(root.join("package.json"), "{}").unwrap();

        assert_eq!(find(&nested, None).as_deref(), Some("web"));
        assert_eq!(find(&root.join("shop/packages"), None).as_deref(), Some("shop"));
        // The marker in the home folder itself does not make everything below it a project.
        assert_eq!(find(&root.join("empty"), Some(&root)), None);
        assert_eq!(find(&root.join("missing/folder"), Some(&root)), None);
        fs::remove_dir_all(&root).unwrap();
    }
}
