//! The small drawing helpers of draw.js that every section shares: the colours `C`, `text`, `tri`, `dia`, `check`,
//! `vline`, the `HALO` of labels, `icon` (a part's group) and `tagW` (a tag chip's width). Each writes elements into the
//! draw list's current buffer.

use super::draw::{Attr, DrawList, Layer, Seg, Tag, Val};
use super::js;
use super::text::{MeasureText, tw};

/// The colours `C` of draw.js.
pub mod colors {
    pub const INK: &str = "#18212d";
    pub const GREY: &str = "#566272";
    pub const FAINT: &str = "#8691a0";
    pub const LINE: &str = "#a9b2be";
    pub const SOFT: &str = "#eef0f3";
    pub const SOFTER: &str = "#f5f6f8";
    pub const WORK: &str = "#178f60";
    pub const WORK_BG: &str = "#ecf9f2";
    pub const WAIT: &str = "#1463dd";
    pub const WAIT_BG: &str = "#e6f0ff";
    pub const FAIL: &str = "#d42a1c";
    pub const FAIL_BG: &str = "#fdebe8";
    pub const REF: &str = "#c97a00";
    pub const REF_BG: &str = "#fff4dc";
    pub const PASS: &str = "#54a889";
    pub const QUIET: &str = "#7a8695";
}

/// `text(x, y, t, size, weight, fill, anchor, extra)`; `halo` is the one `extra` draw.js passes (`HALO`).
#[derive(Debug, Clone, Copy)]
pub struct TextSpec<'a> {
    pub x: f64,
    pub y: f64,
    pub text: &'a str,
    pub size: f64,
    /// 400 when draw.js passes none.
    pub weight: f64,
    pub fill: &'a str,
    /// `start` when draw.js passes none (no attribute written).
    pub anchor: Option<&'a str>,
    /// `stroke="#fff" stroke-width="5" paint-order="stroke" stroke-linejoin="round"`.
    pub halo: bool,
}

/// `text(...)`: one `<text>` element.
pub fn text(list: &mut DrawList, t: &TextSpec<'_>) {
    let mut attrs = vec![
        (Attr::X, Val::Num(js::r1(t.x))),
        (Attr::Y, Val::Num(js::r1(t.y))),
        (Attr::FontSize, Val::Num(t.size)),
        (
            Attr::FontWeight,
            Val::Num(if js::truthy(t.weight) {
                t.weight
            } else {
                400.0
            }),
        ),
        (Attr::Fill, Val::Str(t.fill)),
    ];
    if let Some(a) = t.anchor.filter(|a| !a.is_empty()) {
        attrs.push((Attr::TextAnchor, Val::Str(a)));
    }
    if t.halo {
        attrs.push((Attr::Stroke, Val::Str("#fff")));
        attrs.push((Attr::StrokeWidth, Val::Num(5.0)));
        attrs.push((Attr::PaintOrder, Val::Str("stroke")));
        attrs.push((Attr::StrokeLinejoin, Val::Str("round")));
    }
    list.open(Tag::Text, &attrs);
    list.content(t.text);
    list.end();
}

/// `tri(x, y, s, fill, stroke)`: the triangle of a failure.
pub fn tri(list: &mut DrawList, x: f64, y: f64, s: f64, fill: &str, stroke: Option<&str>) {
    let d = [
        Seg::M(x, y - s),
        Seg::L(x + s, y + s * 0.8),
        Seg::L(x - s, y + s * 0.8),
        Seg::Z,
    ];
    let edge = stroke.filter(|e| !e.is_empty()).unwrap_or(fill);
    list.open(
        Tag::Path,
        &[
            (Attr::D, Val::Path(&d)),
            (Attr::Fill, Val::Str(fill)),
            (Attr::Stroke, Val::Str(edge)),
            (Attr::StrokeWidth, Val::Num(1.6)),
            (Attr::StrokeLinejoin, Val::Str("round")),
        ],
    );
    list.end();
}

/// `dia(x, y, s, fill)`: the diamond of a refusal.
pub fn dia(list: &mut DrawList, x: f64, y: f64, s: f64, fill: &str) {
    let d = [
        Seg::M(x, y - s),
        Seg::L(x + s, y),
        Seg::L(x, y + s),
        Seg::L(x - s, y),
        Seg::Z,
    ];
    list.open(
        Tag::Path,
        &[(Attr::D, Val::Path(&d)), (Attr::Fill, Val::Str(fill))],
    );
    list.end();
}

/// `check(x, cy, col)`: the tick of a pass.
pub fn check(list: &mut DrawList, x: f64, cy: f64, col: &str) {
    let d = [
        Seg::M(x + 1.0, cy),
        Seg::RelL(3.6, 4.0),
        Seg::RelL(6.4, -8.4),
    ];
    list.open(
        Tag::Path,
        &[
            (Attr::D, Val::Path(&d)),
            (Attr::Fill, Val::Str("none")),
            (Attr::Stroke, Val::Str(col)),
            (Attr::StrokeWidth, Val::Num(2.3)),
            (Attr::StrokeLinecap, Val::Str("round")),
            (Attr::StrokeLinejoin, Val::Str("round")),
        ],
    );
    list.end();
}

/// `vline(d, arrow)`: a tree line in `C.line`, width 2, with the arrow marker `url(#arrow)` when given.
pub fn vline(list: &mut DrawList, d: &[Seg], arrow: Option<&str>) {
    let before = list.layer;
    list.set_layer(Layer::Lines);
    let marker = arrow
        .filter(|a| !a.is_empty())
        .map(|a| format!("url(#{a})"));
    let mut attrs = vec![
        (Attr::D, Val::Path(d)),
        (Attr::Fill, Val::Str("none")),
        (Attr::Stroke, Val::Str(colors::LINE)),
        (Attr::StrokeWidth, Val::Num(2.0)),
    ];
    if let Some(m) = marker.as_deref() {
        attrs.push((Attr::MarkerEnd, Val::Str(m)));
    }
    list.open(Tag::Path, &attrs);
    list.end();
    list.set_layer(before);
}

/// A stroked path, with the fill and the round join only when the mark has them.
fn stroke_path(list: &mut DrawList, d: &[Seg], fill: Option<&str>, col: &str, sw: f64, join: bool) {
    let mut attrs = vec![(Attr::D, Val::Path(d))];
    if let Some(f) = fill {
        attrs.push((Attr::Fill, Val::Str(f)));
    }
    attrs.push((Attr::Stroke, Val::Str(col)));
    attrs.push((Attr::StrokeWidth, Val::Num(sw)));
    if join {
        attrs.push((Attr::StrokeLinejoin, Val::Str("round")));
    }
    list.open(Tag::Path, &attrs);
    list.end();
}

/// An unfilled outline of one element kind with the stroke of the mark.
fn outline(list: &mut DrawList, tag: Tag, geometry: &[(Attr, f64)], col: &str) {
    let mut attrs: Vec<(Attr, Val<'_>)> = geometry.iter().map(|&(a, v)| (a, Val::Num(v))).collect();
    attrs.push((Attr::Fill, Val::Str("none")));
    attrs.push((Attr::Stroke, Val::Str(col)));
    attrs.push((Attr::StrokeWidth, Val::Num(1.5)));
    list.open(tag, &attrs);
    list.end();
}

/// `icon(g, x, y, col)`: the mark of a part's group (documents, scripts, stores, tests, otherwise a hook).
pub fn icon(list: &mut DrawList, group: &str, x: f64, y: f64, col: &str) {
    match group {
        "Documents" => {
            let page = [
                Seg::M(x, y),
                Seg::RelH(8.0),
                Seg::RelL(4.0, 4.0),
                Seg::RelV(12.0),
                Seg::RelH(-12.0),
                Seg::RelZ,
            ];
            stroke_path(list, &page, Some("none"), col, 1.5, true);
            let rules = [
                Seg::M(x + 3.0, y + 8.0),
                Seg::RelH(6.0),
                Seg::M(x + 3.0, y + 12.0),
                Seg::RelH(6.0),
            ];
            stroke_path(list, &rules, None, col, 1.2, false);
        }
        "Scripts" => {
            let frame = [
                (Attr::X, x - 1.0),
                (Attr::Y, y + 1.0),
                (Attr::Width, 15.0),
                (Attr::Height, 14.0),
                (Attr::Rx, 2.5),
            ];
            outline(list, Tag::Rect, &frame, col);
            let prompt = [
                Seg::M(x + 2.5, y + 5.0),
                Seg::RelL(3.0, 3.0),
                Seg::RelL(-3.0, 3.0),
                Seg::M(x + 8.0, y + 11.5),
                Seg::RelH(3.5),
            ];
            stroke_path(list, &prompt, Some("none"), col, 1.4, false);
        }
        "Stores and settings" => {
            let top = [
                (Attr::Cx, x + 6.5),
                (Attr::Cy, y + 3.0),
                (Attr::Rx, 6.5),
                (Attr::Ry, 2.8),
            ];
            outline(list, Tag::Ellipse, &top, col);
            let can = [
                Seg::M(x, y + 3.0),
                Seg::RelV(10.0),
                Seg::RelA(6.5, 2.8, 0.0, 0.0, 0.0, 13.0, 0.0),
                Seg::RelV(-10.0),
            ];
            stroke_path(list, &can, Some("none"), col, 1.5, false);
        }
        "Tests and git" => {
            let ring = [(Attr::Cx, x + 6.5), (Attr::Cy, y + 8.0), (Attr::R, 7.0)];
            outline(list, Tag::Circle, &ring, col);
            let tick = [
                Seg::M(x + 3.0, y + 8.0),
                Seg::RelL(2.6, 2.8),
                Seg::RelL(4.6, -5.6),
            ];
            stroke_path(list, &tick, Some("none"), col, 1.5, false);
        }
        _ => {
            let frame = [
                (Attr::X, x),
                (Attr::Y, y + 1.0),
                (Attr::Width, 13.0),
                (Attr::Height, 14.0),
                (Attr::Rx, 3.0),
            ];
            outline(list, Tag::Rect, &frame, col);
            let play = [
                Seg::M(x + 4.5, y + 4.5),
                Seg::RelL(5.0, 3.5),
                Seg::RelL(-5.0, 3.5),
                Seg::RelZ,
            ];
            list.open(
                Tag::Path,
                &[(Attr::D, Val::Path(&play)), (Attr::Fill, Val::Str(col))],
            );
            list.end();
        }
    }
}

/// `tagW(t)`: a tag chip's width, `tw(t, 12.5, 700) + 12`.
#[must_use]
pub fn tag_w(m: &dyn MeasureText, t: &str) -> f64 {
    tw(m, t, 12.5, 700.0) + 12.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::draw::{Decoded, Element};
    use crate::layout::error::LayoutError;
    use crate::layout::text::ApproxMeasure;

    fn attr<'a>(e: &'a Element, name: &str) -> Option<&'a Decoded> {
        e.attrs.iter().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    fn first(list: &DrawList, layer: Layer) -> Result<Element, LayoutError> {
        list.decode(layer)?
            .into_iter()
            .next()
            .ok_or(LayoutError::BadList(0, "empty"))
    }

    #[test]
    fn text_rounds_places_and_adds_the_halo() -> Result<(), LayoutError> {
        let mut l = DrawList::default();
        text(
            &mut l,
            &TextSpec {
                x: 1.26,
                y: 2.0,
                text: "a&b",
                size: 13.0,
                weight: 0.0,
                fill: colors::INK,
                anchor: Some("middle"),
                halo: true,
            },
        );
        let e = first(&l, Layer::Nodes)?;
        assert_eq!(e.tag, "text");
        assert_eq!(e.text.as_deref(), Some("a&b"));
        assert_eq!(attr(&e, "x"), Some(&Decoded::Num(1.3)));
        assert_eq!(attr(&e, "font-weight"), Some(&Decoded::Num(400.0)));
        assert_eq!(
            attr(&e, "text-anchor"),
            Some(&Decoded::Str("middle".into()))
        );
        assert_eq!(
            attr(&e, "paint-order"),
            Some(&Decoded::Str("stroke".into()))
        );
        Ok(())
    }

    #[test]
    fn vline_goes_to_the_lines_and_restores_the_layer() -> Result<(), LayoutError> {
        let mut l = DrawList::default();
        vline(&mut l, &[Seg::M(0.0, 0.0), Seg::V(5.0)], Some("ar"));
        assert!(l.nodes.is_empty());
        assert_eq!(l.layer, Layer::Nodes);
        let e = first(&l, Layer::Lines)?;
        assert_eq!(
            attr(&e, "marker-end"),
            Some(&Decoded::Str("url(#ar)".into()))
        );
        assert_eq!(attr(&e, "stroke"), Some(&Decoded::Str(colors::LINE.into())));
        Ok(())
    }

    #[test]
    fn tri_strokes_in_the_fill_when_no_stroke_is_given() -> Result<(), LayoutError> {
        let mut l = DrawList::default();
        tri(&mut l, 10.0, 10.0, 5.0, colors::FAIL, None);
        let e = first(&l, Layer::Nodes)?;
        assert_eq!(attr(&e, "stroke"), Some(&Decoded::Str(colors::FAIL.into())));
        Ok(())
    }

    #[test]
    fn each_group_has_its_own_icon() -> Result<(), LayoutError> {
        let mut seen = Vec::new();
        for g in [
            "Documents",
            "Scripts",
            "Stores and settings",
            "Tests and git",
            "Hooks",
        ] {
            let mut l = DrawList::default();
            icon(&mut l, g, 0.0, 0.0, colors::GREY);
            seen.push(
                l.decode(Layer::Nodes)?
                    .iter()
                    .map(|e| e.tag.clone())
                    .collect::<Vec<_>>(),
            );
        }
        let pair = |a: &str, b: &str| Some(vec![a.to_string(), b.to_string()]);
        assert_eq!(seen.first().cloned(), pair("path", "path"));
        assert_eq!(seen.get(1).cloned(), pair("rect", "path"));
        assert_eq!(seen.get(2).cloned(), pair("ellipse", "path"));
        assert_eq!(seen.get(3).cloned(), pair("circle", "path"));
        assert_eq!(seen.get(4).cloned(), pair("rect", "path"));
        Ok(())
    }

    #[test]
    fn tag_chip_is_the_text_plus_twelve() {
        assert!(js::feq(
            tag_w(&ApproxMeasure, "BR1"),
            3.0 * 12.5 * 0.56 + 12.0
        ));
    }
}
