//! One key for one Windows path (FM-22): forward slashes, no verbatim prefix, case-folded; the original is kept
//! by the caller for display.

/// The comparison key of a path.
#[must_use]
pub fn path_key(path: &str) -> String {
    let mut s = path.replace('\\', "/");
    if let Some(rest) = s.strip_prefix("//?/") {
        s = rest.to_string();
    }
    let mut out = String::new();
    let mut last_slash = false;
    for c in s.chars() {
        if c == '/' {
            if !last_slash {
                out.push('/');
            }
            last_slash = true;
        } else {
            last_slash = false;
            out.extend(c.to_lowercase());
        }
    }
    while out.len() > 1 && out.ends_with('/') && !out.ends_with(":/") {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_drive_letter_case_is_one_key() {
        assert_eq!(path_key("C:/Users/x"), path_key("c:/users/x"));
    }

    #[test]
    fn paths_verbatim_prefix_is_dropped() {
        assert_eq!(path_key(r"\\?\C:\Users\x"), path_key("C:/Users/x"));
    }

    #[test]
    fn paths_mixed_slashes_are_one_key() {
        assert_eq!(path_key(r"C:\Users/x\y"), path_key("C:/Users/x/y"));
    }

    #[test]
    fn paths_spaces_and_non_ascii_are_kept() {
        assert_eq!(
            path_key("C:\\My Docs\\\\\u{e9}t\u{e9}"),
            "c:/my docs/\u{e9}t\u{e9}"
        );
    }

    #[test]
    fn paths_over_260_characters_are_one_key() {
        let long = format!("C:/{}", "a/".repeat(200));
        assert_eq!(path_key(&long), path_key(&long.replace('/', r"\")));
    }
}
