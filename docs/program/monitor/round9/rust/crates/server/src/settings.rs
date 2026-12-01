//! The page's stored settings in a file the program owns (FAILURE-MODES.md FM-33). The window program keeps the
//! page's `localStorage` here, so a page served from another origin (another port, when 7419 is taken) finds its
//! settings again. The file holds one JSON object whose values are strings, as `localStorage` holds them.
//!
//! - `GET /settings`: the file's object, or `null` when there is no file or it holds something else.
//! - `POST /settings`: the body (an object of strings) replaces the file.
//!
//! Only the window program answers these routes; the server program answers them 404 as before.

use std::io::{Error, ErrorKind};
use std::path::Path;

use crate::js::{self, Json};

/// The stored settings as JSON text: an object of strings, or `null` when the file is absent or holds anything else.
pub fn load(file: &Path) -> String {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|text| object_of_strings(&text))
        .map_or_else(|| "null".to_owned(), |v| js::stringify(&v))
}

/// Replaces the file with `body` when it is a JSON object of strings: written beside the file first, then renamed
/// over it, so a reader never sees half a file.
///
/// # Errors
/// `InvalidData` when the body is not an object of strings; the file system's error when it cannot be written.
pub fn save(file: &Path, body: &[u8]) -> std::io::Result<()> {
    let text = std::str::from_utf8(body).map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
    let value = object_of_strings(text)
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, "not an object of strings"))?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let fresh = file.with_extension("new");
    std::fs::write(&fresh, js::stringify(&value))?;
    std::fs::rename(&fresh, file)
}

fn object_of_strings(text: &str) -> Option<Json> {
    match js::parse(text)? {
        Json::Obj(fields) if fields.iter().all(|(_, v)| matches!(v, Json::Str(_))) => {
            Some(Json::Obj(fields))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{load, save};
    use std::io::ErrorKind;

    fn folder(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("server-settings-{name}-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        d
    }

    #[test]
    fn settings_round_trip_through_the_file() {
        let d = folder("trip");
        let file = d.join("data").join("page-settings.json");
        assert_eq!(load(&file), "null", "no file: null");
        let body = r#"{"__checks_kept":"yes","zoom":"2","quote":"a \"b\" é"}"#;
        assert!(
            save(&file, body.as_bytes()).is_ok(),
            "the folder is made and the file written"
        );
        assert_eq!(
            load(&file),
            r#"{"__checks_kept":"yes","zoom":"2","quote":"a \"b\" é"}"#
        );
        assert!(
            save(&file, b"{}").is_ok(),
            "an empty object replaces the old one"
        );
        assert_eq!(load(&file), "{}");
        assert!(
            !file.with_extension("new").exists(),
            "the file written beside is renamed"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn settings_refuse_what_is_not_an_object_of_strings() {
        let d = folder("refuse");
        let file = d.join("page-settings.json");
        assert!(save(&file, br#"{"a":"1"}"#).is_ok());
        for bad in [&b"[1]"[..], b"{\"a\":1}", b"null", b"{", b"\xff"] {
            let refused = save(&file, bad).map_err(|e| e.kind());
            assert_eq!(refused, Err(ErrorKind::InvalidData));
        }
        assert_eq!(
            load(&file),
            r#"{"a":"1"}"#,
            "a refused body leaves the file as it was"
        );
        assert!(std::fs::write(&file, "[\"x\"]").is_ok());
        assert_eq!(
            load(&file),
            "null",
            "a file holding something else reads as none"
        );
        std::fs::remove_dir_all(&d).ok();
    }
}
