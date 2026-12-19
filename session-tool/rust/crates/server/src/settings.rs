//! The page's stored settings in a file the program owns (FAILURE-MODES.md FM-33). The window program keeps the
//! page's `localStorage` here, so a page served from another origin (another port, when 7419 is taken) finds its
//! settings again. The file holds one JSON object whose values are strings, as `localStorage` holds them.
//!
//! - `GET /settings`: the file's object, or `null` when there is no file or it holds something else.
//! - `POST /settings`: the body (an object of strings) replaces the file.
//!
//! The page keeps where he put each box under [`BOX_PLACES_KEY`], as text `id,x,y;id,x,y` (the ids percent-encoded):
//! that is how a moved box keeps its place across a restart, whatever port the page was served on (his point 5, R-013,
//! FM-33). A body whose box places do not read, or that is over [`MAX_BODY`], is refused and the file stays as it was,
//! so a bad write can never cost him the places he had.
//!
//! Only the window program answers these routes; the server program answers them 404 as before.

use std::io::{Error, ErrorKind};
use std::path::Path;

use crate::js::{self, Json};

/// The settings key that holds the boxes' places.
pub const BOX_PLACES_KEY: &str = "boxPlaces";
/// The most boxes' places kept (the page keeps no more either).
pub const MAX_PLACES: usize = 2_000;
/// The largest body saved, in bytes.
pub const MAX_BODY: usize = 1 << 20;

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
    if body.len() > MAX_BODY {
        return Err(Error::new(ErrorKind::InvalidData, "body too large"));
    }
    let text = std::str::from_utf8(body).map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
    let value = object_of_strings(text)
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, "not an object of strings"))?;
    if let Some(Json::Str(places)) = value.get(BOX_PLACES_KEY)
        && !places_read(places)
    {
        return Err(Error::new(ErrorKind::InvalidData, "box places do not read"));
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let fresh = file.with_extension("new");
    std::fs::write(&fresh, js::stringify(&value))?;
    std::fs::rename(&fresh, file)
}

/// Whether a box-places text is `id,x,y;...` with finite numbers and at most [`MAX_PLACES`] entries.
fn places_read(text: &str) -> bool {
    let entries: Vec<&str> = text.split(';').filter(|e| !e.is_empty()).collect();
    entries.len() <= MAX_PLACES
        && entries.iter().all(|e| {
            let f: Vec<&str> = e.split(',').collect();
            matches!(f.as_slice(), [id, x, y]
                if !id.is_empty()
                    && x.parse::<f64>().is_ok_and(f64::is_finite)
                    && y.parse::<f64>().is_ok_and(f64::is_finite))
        })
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
    use super::{BOX_PLACES_KEY, load, save};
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
    fn box_places_are_kept_and_a_bad_text_is_refused() {
        let d = folder("places");
        let file = d.join("page-settings.json");
        let good = format!("{{\"{BOX_PLACES_KEY}\":\"s1,12.5,-40;s%2F2,0,8\"}}");
        assert!(save(&file, good.as_bytes()).is_ok());
        assert_eq!(load(&file), good, "his places come back after a restart");
        for bad in [
            "s1,12",
            "s1,x,3",
            ",1,2",
            "s1,1,2,3",
            "s1,1e999,2",
            "s1,NaN,2",
        ] {
            let body = format!("{{\"{BOX_PLACES_KEY}\":\"{bad}\"}}");
            let refused = save(&file, body.as_bytes()).map_err(|e| e.kind());
            assert_eq!(refused, Err(ErrorKind::InvalidData), "{bad}");
        }
        let many = vec!["a,1,1"; super::MAX_PLACES + 1].join(";");
        let body = format!("{{\"{BOX_PLACES_KEY}\":\"{many}\"}}");
        assert!(save(&file, body.as_bytes()).is_err(), "over the count");
        assert_eq!(
            load(&file),
            good,
            "a refused write leaves the places as they were"
        );
        let huge = vec![b'x'; super::MAX_BODY + 1];
        assert!(save(&file, &huge).is_err(), "over the size");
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
