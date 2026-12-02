//! fp-M4's oracle (C-094, R-009; his pane is about 600 px): at 800 x 600 and 600 x 800 the first view keeps "You" and the
//! first waiting box on the stage with no sideways scroll, at scale 0.95 or more. The expected values are the rule of
//! C-094 (`fp-page.mjs` `pageReach`: left >= -1, right <= width + 1, top >= -1, top < height - 4), worked out here from
//! boxes in the picture's own units, never from the code's output (FM-01).

use picture::layout::hits::Bounds;
use picture::logic::camera::{FLOOR, Stage, first_scroll, fit_cam, max_width};

const SIZES: [(f64, f64); 2] = [(800.0, 600.0), (600.0, 800.0)];

/// The stage a window of `w` x `h` leaves under the header (about 135 px at 800 x 600, as the page measured).
fn stage_of(w: f64, h: f64) -> Stage {
    Stage {
        w: w - 10.0,
        h: h - 135.0,
    }
}

fn b(x0: f64, y0: f64, x1: f64, y1: f64) -> Bounds {
    Bounds { x0, y0, x1, y1 }
}

/// A picture as wide as the layout is allowed (`max_width`) and tall: "You" at the top, a wait box far down.
fn picture(stage: Stage, wait_top: f64) -> (Bounds, Bounds, Bounds) {
    let mw = max_width(stage.w);
    (
        b(0.0, 0.0, mw, wait_top + 400.0),
        b(mw / 2.0 - 40.0, 10.0, mw / 2.0 + 40.0, 40.0),
        b(20.0, wait_top, 250.0, wait_top + 80.0),
    )
}

/// Where a box is on the stage after the first view, as C-094 reads it.
fn on_stage(
    bx: &Bounds,
    cam: &picture::logic::camera::Cam,
    scroll: [f64; 2],
    stage: Stage,
) -> bool {
    let (l, r) = (
        bx.x0 * cam.s + cam.tx - scroll[0],
        bx.x1 * cam.s + cam.tx - scroll[0],
    );
    let (t, bt) = (
        bx.y0 * cam.s + cam.ty - scroll[1],
        bx.y1 * cam.s + cam.ty - scroll[1],
    );
    l >= -1.0 && r <= stage.w + 1.0 && t >= -1.0 && bt <= stage.h && t < stage.h - 4.0
}

#[test]
fn you_and_the_first_wait_are_on_the_first_view_at_a_narrow_window() {
    for (w, h) in SIZES {
        let stage = stage_of(w, h);
        for wait_top in [300.0, 520.0, 900.0] {
            let (bb, you, wait) = picture(stage, wait_top);
            let cam = fit_cam(&bb, stage);
            assert!(cam.s >= FLOOR, "{w}x{h}: scale {} under the floor", cam.s);
            assert_eq!(cam.w, 0.0, "{w}x{h}: the picture scrolls sideways");
            let at = first_scroll(&cam, stage, Some(&you), Some(&wait));
            assert_eq!(at[0], 0.0, "{w}x{h}: the first view starts sideways");
            assert!(
                on_stage(&wait, &cam, at, stage),
                "{w}x{h} wait at {wait_top}: not on the first view (scroll {at:?})"
            );
            let both_fit = (wait.y1 - you.y0) * cam.s + 16.0 <= stage.h;
            if both_fit {
                assert!(
                    on_stage(&you, &cam, at, stage),
                    "{w}x{h} wait at {wait_top}: You left the first view"
                );
            }
        }
    }
}

#[test]
fn a_picture_that_fits_or_has_no_wait_opens_at_the_top() {
    let stage = stage_of(800.0, 600.0);
    let (_, you, wait) = picture(stage, 300.0);
    let small = b(0.0, 0.0, 400.0, 300.0);
    let cam = fit_cam(&small, stage);
    assert_eq!(
        first_scroll(&cam, stage, Some(&you), Some(&wait)),
        [0.0, 0.0]
    );
    let (tall, you, _) = picture(stage, 900.0);
    let cam = fit_cam(&tall, stage);
    assert_eq!(first_scroll(&cam, stage, Some(&you), None), [0.0, 0.0]);
}

#[test]
fn a_wait_already_in_view_does_not_move_the_picture() {
    let stage = stage_of(600.0, 800.0);
    let (bb, you, wait) = picture(stage, 120.0);
    let cam = fit_cam(&bb, stage);
    assert_eq!(
        first_scroll(&cam, stage, Some(&you), Some(&wait)),
        [0.0, 0.0]
    );
}

#[test]
fn the_scroll_never_passes_what_the_stage_can_scroll() {
    let stage = stage_of(800.0, 600.0);
    let (bb, you, wait) = picture(stage, 5000.0);
    let cam = fit_cam(&bb, stage);
    let at = first_scroll(&cam, stage, Some(&you), Some(&wait));
    assert!(
        at[1] <= cam.h - stage.h + 1e-9,
        "scroll {at:?} past the end {}",
        cam.h - stage.h
    );
}
