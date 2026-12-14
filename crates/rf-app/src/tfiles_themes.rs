//! (tFiles) The themes of the repository come with the app: on start, each one the themes folder has never had is written into it,
//! so Settings › Appearance › Theme folder lists them without a trip to the Add-ons store. A theme the user deletes stays deleted:
//! `.tfiles-bundled` in the themes folder remembers which ones were brought once. build.rs reads `themes/*/theme.toml` into the list.

use std::path::Path;

/// (id, the theme.toml's text) of every theme in the repository's `themes` folder.
const BUNDLED: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/tfiles_themes.rs"));

const MARKER: &str = ".tfiles-bundled";

/// Writes the bundled themes the themes folder has not had yet. Quiet: a theme that cannot be written is simply not there.
pub fn bring() {
    if let Some(dir) = crate::themes::dir() {
        bring_into(&dir);
    }
}

fn bring_into(dir: &Path) {
    let marker = dir.join(MARKER);
    let had = std::fs::read_to_string(&marker).unwrap_or_default();
    let had: Vec<&str> = had.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut brought: Vec<&str> = had.clone();
    for (id, text) in BUNDLED {
        if had.contains(id) {
            continue;
        }
        let file = dir.join(id).join("theme.toml");
        // (one already there, from the store or the user's own, is left as it is)
        if !file.exists() && (std::fs::create_dir_all(dir.join(id)).is_err() || std::fs::write(&file, text).is_err()) {
            continue;
        }
        brought.push(id);
    }
    if brought.len() != had.len() {
        let _ = std::fs::write(&marker, brought.join("\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundled_themes_are_written_once() {
        assert!(BUNDLED.len() >= 13, "build.rs found {} themes", BUNDLED.len());
        let dir = std::env::temp_dir().join(format!("tfiles-themes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        bring_into(&dir);
        let (first, _) = BUNDLED[0];
        assert!(dir.join(first).join("theme.toml").is_file());
        // deleted by the user: not brought back
        std::fs::remove_dir_all(dir.join(first)).unwrap();
        bring_into(&dir);
        assert!(!dir.join(first).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
