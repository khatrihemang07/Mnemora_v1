//! How `build.rs` reads the app's version from `tauri.conf.json`. A file of its own so that the
//! tests can compile it too.

/// The app's version: the file's own key (two spaces of indent), not one inside a section.
/// `None` when it is missing or empty, and then the build must fail.
pub fn configured(conf: &str) -> Option<&str> {
    conf.lines()
        .find_map(|line| line.strip_prefix("  \"version\": \"")?.split_once('"'))
        .map(|(version, _)| version)
        .filter(|version| !version.is_empty())
}

#[cfg(test)]
mod tests {
    use super::configured;

    #[test]
    fn the_version_is_the_files_own_key() {
        let conf = "{\n  \"version\": \"1.2.3\",\n  \"app\": {}\n}\n";
        assert_eq!(configured(conf), Some("1.2.3"));
    }

    #[test]
    fn a_missing_or_empty_version_is_none() {
        for conf in [
            "{}",
            "{\n  \"version\": \"\"\n}\n",
            "{\n  \"app\": {\n    \"version\": \"1.2.3\"\n  }\n}\n",
        ] {
            assert_eq!(configured(conf), None, "{conf}");
        }
    }
}
