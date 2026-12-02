//! Refusal 3, the pass: `passState(root, kind)` and `journalRecord(root, id)` of the JavaScript hook, and SHA-256
//! with std alone (FM-26) for the pass's `sha256`.

use super::form::{self, read};
use crate::shared::input;
use crate::shared::js;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// The folder of the hypotheses below the root.
pub const HYP_DIR: &str = "docs/program/hypotheses";

/// The records of `library/journal` by id (a later record of the same id replaces an earlier one), walked in the
/// order `readdirSync` gives.
#[must_use]
pub fn journal(root: &Path) -> HashMap<String, Value> {
    fn walk(d: &Path, out: &mut HashMap<String, Value>) {
        let Ok(es) = fs::read_dir(d) else {
            return;
        };
        for e in es.flatten() {
            let p = e.path();
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                walk(&p, out);
            } else if e.file_name().to_string_lossy().ends_with(".jsonl") {
                for l in read(&p).unwrap_or_default().split('\n') {
                    if !l.starts_with('{') {
                        continue;
                    }
                    if let Some(o) = input::parse_text(l)
                        && let Some(id) = o.get("id").and_then(Value::as_str)
                    {
                        out.insert(id.to_owned(), o);
                    }
                }
            }
        }
    }
    let mut out = HashMap::new();
    walk(&root.join("library").join("journal"), &mut out);
    out
}

/// `/^<kind>-HYPOTHESIS-.*\.md$/i`.
fn is_kind_file(name: &str, kind: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let head = format!("{}-hypothesis-", kind.to_ascii_lowercase());
    lower.starts_with(&head)
        && lower.len() >= head.len().saturating_add(3)
        && lower.ends_with(".md")
        && !name.contains(['\n', '\r', '\u{2028}', '\u{2029}'])
}

/// `passState(root, kind)`: `Ok(Ok(file))` when a hypothesis of the kind has a valid pass, `Ok(Err(fault))` when
/// none has, `Err(message)` where the JavaScript throws (a pass that is JSON `null`, a hypothesis that cannot be
/// read).
///
/// # Errors
/// The message of the JavaScript's exception.
pub fn state(
    root: &Path,
    kind: &str,
    journal: &HashMap<String, Value>,
) -> Result<Result<String, String>, String> {
    let dir = root.join(HYP_DIR);
    let names: Vec<String> = fs::read_dir(&dir)
        .map(|es| {
            es.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| is_kind_file(n, kind))
                .collect()
        })
        .unwrap_or_default();
    if names.is_empty() {
        return Ok(Err(format!(
            "there is no {HYP_DIR}/{kind}-HYPOTHESIS-*.md yet"
        )));
    }
    let mut faults = Vec::new();
    for n in names {
        let f = dir.join(&n);
        let rel = format!("{HYP_DIR}/{n}");
        let pass_path = dir.join(format!("{n}.pass.json"));
        let Some(pj) = read(&pass_path) else {
            faults.push(format!("{rel} has no pass ({n}.pass.json)"));
            continue;
        };
        let Some(pass) = input::parse_text(&pj) else {
            faults.push(format!("{n}.pass.json is not valid JSON"));
            continue;
        };
        if pass.is_null() {
            return Err("Cannot read properties of null (reading 'sha256')".to_owned());
        }
        let bytes = fs::read(&f).map_err(|e| {
            if f.is_dir() {
                "EISDIR: illegal operation on a directory, read".to_owned()
            } else {
                e.to_string()
            }
        })?;
        let field = |k: &str| {
            pass.get(k)
                .filter(|v| js::truthy(v))
                .map(js::to_string)
                .unwrap_or_default()
        };
        if field("sha256").to_lowercase() != sha256_hex(&bytes) {
            faults.push(format!(
                "{rel} has changed since its pass (the hash differs), so the pass is void"
            ));
            continue;
        }
        let text = String::from_utf8_lossy(&bytes);
        if let Some(first) = form::check(&text, root).first() {
            faults.push(format!("{rel} fails the form check ({first})"));
            continue;
        }
        let ruling = field("ruling");
        let rec = journal.get(&ruling);
        let owner = rec.is_some_and(|r| {
            r.get("kind").and_then(Value::as_str) == Some("ruling")
                && r.get("status").and_then(Value::as_str) == Some("owner")
        });
        if !owner {
            faults.push(format!(
                "the pass of {rel} names ruling \"{ruling}\", which is not an owner ruling in library/journal"
            ));
            continue;
        }
        return Ok(Ok(rel));
    }
    Ok(Err(faults.join("; ")))
}

/// SHA-256's round constants.
const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// `createHash('sha256').update(data).digest('hex')`.
#[must_use]
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let bits = u64::try_from(data.len())
        .unwrap_or(u64::MAX)
        .wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for block in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (slot, four) in w.iter_mut().zip(block.as_chunks::<4>().0) {
            *slot = u32::from_be_bytes(*four);
        }
        for t in 16_usize..64 {
            let get = |k: usize| w.get(t.wrapping_sub(k)).copied().unwrap_or_default();
            let (w2, w7, w15, w16) = (get(2), get(7), get(15), get(16));
            let s0 = w15.rotate_right(7) ^ w15.rotate_right(18) ^ (w15 >> 3);
            let s1 = w2.rotate_right(17) ^ w2.rotate_right(19) ^ (w2 >> 10);
            if let Some(slot) = w.get_mut(t) {
                *slot = w16.wrapping_add(s0).wrapping_add(w7).wrapping_add(s1);
            }
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for (kt, wt) in K.iter().zip(w.iter()) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(*kt)
                .wrapping_add(*wt);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(s0.wrapping_add(maj));
        }
        for (s, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *s = s.wrapping_add(v);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_digests() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }
}
