//! Label placement at level 3 (draw.js "the title; how many links have a line; the fold …; what the counts do not
//! see"): the title of the files view (or the picked file and its link counts), the sentence on how many links have a
//! line placed beside the title when it fits and wrapped under the files when not, the fold/unfold button, and the
//! note on what the counts do not see. Returns `r.sel`.

use super::SelInfo;
use super::draw::{Attr, Tag, Val};
use super::files::{Extra, Files};
use super::js;
use super::shapes::{TextSpec, colors, text};
use super::text::{tw, wrap};
use super::tracks::tracks;
use super::tree::Tree;
use super::{Ctx, Out, Put};

const NOTE: &str = "Reads and writes are counted over the whole day, from each tool call. A read done by a shell command is not counted; a path built while a script runs is not seen. A link is one file naming another by its path; click a file to see its links.";

/// One `<text>` in the open node.
fn put_t(out: &mut Out, at: (f64, f64), t: &str, style: (f64, f64, &str), halo: bool) {
    text(
        &mut out.list,
        &TextSpec {
            x: at.0,
            y: at.1,
            text: t,
            size: style.0,
            weight: style.1,
            fill: style.2,
            anchor: None,
            halo,
        },
    );
}

/// A node of kind `lab` at `at` of size `size`, opened.
fn open_lab(out: &mut Out, key: &str, at: (f64, f64), size: (f64, f64)) {
    out.begin_put(&Put {
        key,
        kind: "lab",
        x: at.0,
        y: at.1,
        w: size.0,
        h: size.1,
        act: "",
        back: false,
        tip: "",
    });
}

/// `lab:files`, `fx:fold`, `lab:lines`, `lab:limits`; `drawn` is `(nLines, nMarked)` from the tracks.
pub fn draw_file_labels(
    ctx: &Ctx<'_>,
    tree: &Tree,
    files: &Files,
    drawn: (f64, f64),
    out: &mut Out,
) -> Option<SelInfo> {
    let tag = tree
        .focus
        .and_then(|i| tree.all.get(i))
        .map_or("", |n| n.tag.as_str());
    let m = ctx.measure;
    let sel = ctx.cfg.sel.as_str();
    let (n_lines, n_marked) = drawn;
    let sel_part = if sel.is_empty() {
        None
    } else {
        ctx.day.parts.get(sel)
    };
    let sel_used = !sel.is_empty() && files.files.iter().any(|e| e.id == sel);
    let picked = sel_part.filter(|_| sel_used);
    let n_out = files.lout.len();
    let n_in = files.lin.len();
    let mut title = if files.files.is_empty() {
        format!("{tag} read or wrote no file in its run so far")
    } else {
        format!("Files {tag} and its helpers read or wrote in its run")
    };
    let mut sel_info = None;
    if let Some(p) = picked {
        let files_word = if n_out == 1 { " file" } else { " files" };
        let names = if n_in == 1 { " names it" } else { " name it" };
        let tail = if n_out.saturating_add(n_in) > 0 {
            format!(": names {n_out}{files_word} · {n_in}{names}")
        } else {
            ": no link to another file was found".to_string()
        };
        title = format!("{}{tail}", p.name);
        sel_info = Some(SelInfo {
            id: sel.to_string(),
            out: js::num(n_out),
            inn: js::num(n_in),
            lines: 0.0,
            marked: 0.0,
            folded: files.n_fold,
            most: js::num(tracks().len()),
        });
    }
    let tcol = if picked.is_some() {
        colors::INK
    } else {
        colors::GREY
    };
    if let Some(s) = sel_info.as_mut() {
        s.lines = n_lines;
        s.marked = n_marked - n_lines;
    }
    let mut sub = String::new();
    if js::truthy(n_lines) && n_marked > n_lines {
        sub = format!(
            "Lines go to the {n_lines} files linked most often. The other {} are outlined and say how they are linked.",
            n_marked - n_lines
        );
    } else if js::truthy(n_marked) && !js::truthy(n_lines) {
        let be = if js::feq(n_marked, 1.0) {
            "file is"
        } else {
            "files are"
        };
        sub = format!("The {n_marked} linked {be} outlined and say how they are linked.");
    }
    let all_w = files.all_w;
    let title_w = tw(m, &title, 14.5, 700.0);
    let sub_fits =
        !sub.is_empty() && title_w + 16.0 + tw(m, &sub, 13.5, 400.0) <= js::max(all_w, 300.0);
    let x0 = -all_w / 2.0;
    open_lab(out, "lab:files", (x0, files.y_f - 30.0), (300.0, 20.0));
    put_t(out, (0.0, 14.0), &title, (14.5, 700.0, tcol), true);
    if sub_fits {
        put_t(
            out,
            (title_w + 16.0, 14.0),
            &sub,
            (13.5, 400.0, colors::GREY),
            true,
        );
    }
    out.list.end();
    let mut yb = files.files_bottom + 12.0;
    let lw = js::max(300.0, js::min(all_w, 1100.0));
    let n_open = files
        .files
        .iter()
        .filter(|e| e.extra != Extra::No && e.extra != Extra::Sel)
        .count();
    let n_fold = files.n_fold;
    if js::truthy(n_fold) || n_open > 0 {
        let ct = if js::truthy(n_fold) {
            let (be, it) = if js::feq(n_fold, 1.0) {
                ("file is", "it")
            } else {
                ("files are", "them")
            };
            format!("{n_fold} more linked {be} not used by {tag} · show {it}")
        } else {
            let w = if n_open == 1 { "file" } else { "files" };
            format!("Fold the {n_open} linked {w} {tag} has not used")
        };
        let cw = tw(m, &ct, 13.5, 600.0) + 30.0;
        let tip = if js::truthy(n_fold) {
            "Show the linked files this session has not used"
        } else {
            "Fold them into one count again"
        };
        out.begin_put(&Put {
            key: "fx:fold",
            kind: "part",
            x: x0,
            y: yb,
            w: cw,
            h: 30.0,
            act: "unfold",
            back: false,
            tip,
        });
        out.list.open(
            Tag::Rect,
            &[
                (Attr::Class, Val::Str("hit")),
                (Attr::X, Val::Num(0.0)),
                (Attr::Y, Val::Num(0.0)),
                (Attr::Width, Val::Num(js::r1(cw))),
                (Attr::Height, Val::Num(30.0)),
                (Attr::Rx, Val::Num(15.0)),
                (Attr::Fill, Val::Str("#fff")),
                (Attr::Stroke, Val::Str("#8a95a3")),
                (Attr::StrokeWidth, Val::Num(1.3)),
                (Attr::StrokeDasharray, Val::Str("5 3")),
            ],
        );
        out.list.end();
        put_t(out, (15.0, 20.0), &ct, (13.5, 600.0, colors::INK), false);
        out.list.end();
        yb += 42.0;
    }
    if !sub.is_empty() && !sub_fits {
        let sl = wrap(m, &sub, 13.5, 400.0, lw, 3.0);
        let h = js::num(sl.len()) * 18.0;
        open_lab(out, "lab:lines", (x0, yb), (lw, h + 2.0));
        for (i, l) in sl.iter().enumerate() {
            put_t(
                out,
                (0.0, 14.0 + js::num(i) * 18.0),
                l,
                (13.5, 400.0, colors::GREY),
                false,
            );
        }
        out.list.end();
        yb += h + 8.0;
    }
    let note = wrap(m, NOTE, 12.5, 400.0, lw, 5.0);
    open_lab(
        out,
        "lab:limits",
        (x0, yb + 2.0),
        (lw, js::num(note.len()) * 17.0 + 2.0),
    );
    for (i, l) in note.iter().enumerate() {
        put_t(
            out,
            (0.0, 13.0 + js::num(i) * 17.0),
            l,
            (12.5, 400.0, colors::FAINT),
            false,
        );
    }
    out.list.end();
    sel_info
}
