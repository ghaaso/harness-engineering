//! fp-P5's oracle (step 6.3; R-090, his point 10 on the page; I7, I9 of IMPECCABLE-RUN): `say` draws recorded plain,
//! worked out with the one dash and not known in its own style with the words "not known"; its mark is the weakest fact
//! under it; the text carries its provenance for a screen reader; `statements()` lists every said text with its records,
//! and a text with nothing under it is listed with no record. On the skeleton (`say` draws nothing, no statements) every
//! test here fails.

use picture::layout::draw::{
    Attr, Decoded, DrawList, Element, Layer, NOT_KNOWN_CLASS, NodeHead, Seg, Tag, Val,
    WORKED_OUT_CLASS,
};
use picture::layout::text::{self, TextRole};
use truth::{About, Basis, Fact, Known, Place, Rule, Starter, Stated, Statement, Status, Why};

type Res = Result<(), String>;

fn line(n: u64) -> Known<()> {
    Known::recorded(
        (),
        Place::SessionLine {
            file: "s1.jsonl".to_string(),
            line: n,
        },
    )
}

fn worked() -> Known<()> {
    Known::worked_out((), Rule::InATurn)
}

fn unknown() -> Known<()> {
    Known::not_known(Why::NoRecord)
}

/// Says `text` on `under` in one `<text>` with `attrs`, and gives the decoded lines buffer.
fn said_in_text(
    attrs: &[(Attr, Val<'_>)],
    text: &str,
    under: &[Known<()>],
) -> Result<(DrawList, Vec<Element>), String> {
    let mut l = DrawList::default();
    l.set_layer(Layer::Lines);
    l.open(Tag::Text, attrs);
    l.say(text, under);
    l.end();
    let got = l.decode(Layer::Lines).map_err(|e| format!("{e:?}"))?;
    Ok((l, got))
}

fn attr<'a>(e: &'a Element, name: &str) -> Option<&'a Decoded> {
    e.attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v)
}

fn class(e: &Element) -> Option<String> {
    match attr(e, "class") {
        Some(Decoded::Str(s)) => Some(s.clone()),
        _ => None,
    }
}

/// The `<g>` say puts round the text: its `<title>` and its `<text>`.
fn wrapped(got: &[Element]) -> Result<(&Element, &Element), String> {
    let [g] = got else {
        return Err(format!("{} elements at the top, not one", got.len()));
    };
    if g.tag != "g" {
        return Err(format!("the text is in a {}, not a g", g.tag));
    }
    match g.children.as_slice() {
        [title, text] if title.tag == "title" && text.tag == "text" => Ok((title, text)),
        other => Err(format!(
            "the g holds {} children, not a title then a text",
            other.len()
        )),
    }
}

#[test]
fn recorded_is_drawn_plain() -> Res {
    let (l, got) = said_in_text(&[(Attr::X, Val::Num(4.0))], "Kit build", &[line(3)])?;
    let (title, t) = wrapped(&got)?;
    assert_eq!(t.text.as_deref(), Some("Kit build"));
    assert_eq!(class(t), None, "recorded carries no mark");
    assert_eq!(attr(t, "x"), Some(&Decoded::Num(4.0)));
    assert_eq!(
        title.text.as_deref(),
        Some("recorded: recorded in s1.jsonl, line 3")
    );
    let st = l.statements();
    assert_eq!(st.len(), 1);
    assert_eq!(
        st.first().map(|s| (s.text.as_str(), s.mark)),
        Some(("Kit build", Basis::Recorded))
    );
    Ok(())
}

#[test]
fn worked_out_carries_the_one_dash() -> Res {
    let (l, got) = said_in_text(&[], "working", &[line(2), worked()])?;
    let (title, t) = wrapped(&got)?;
    assert_eq!(t.text.as_deref(), Some("working"));
    assert_eq!(class(t).as_deref(), Some(WORKED_OUT_CLASS));
    assert_eq!(
        title.text.as_deref(),
        Some("worked out: recorded in s1.jsonl, line 2; worked out by the rule \"in a turn\"")
    );
    assert_eq!(
        l.statements().first().map(|s| s.mark),
        Some(Basis::WorkedOut)
    );
    Ok(())
}

#[test]
fn not_known_has_its_own_style_and_says_so() -> Res {
    let (l, got) = said_in_text(&[], "finished", &[line(1), worked(), unknown()])?;
    let (title, t) = wrapped(&got)?;
    assert_eq!(t.text.as_deref(), Some("finished (not known)"));
    assert_eq!(class(t).as_deref(), Some(NOT_KNOWN_CLASS));
    assert!(title.text.as_deref().is_some_and(
        |w| w.starts_with("not known: ") && w.ends_with("not known: no record tells it")
    ));
    let st = l.statements().first().ok_or("no statement")?;
    assert_eq!(
        (st.text.as_str(), st.mark),
        ("finished (not known)", Basis::NotKnown)
    );
    assert_eq!(st.under.len(), 3);
    Ok(())
}

#[test]
fn a_text_that_already_says_not_known_is_kept() -> Res {
    let (_, got) = said_in_text(&[], "starter not known", &[unknown()])?;
    let (_, t) = wrapped(&got)?;
    assert_eq!(t.text.as_deref(), Some("starter not known"));
    let (_, got) = said_in_text(&[], "", &[unknown()])?;
    let (_, t) = wrapped(&got)?;
    assert_eq!(t.text.as_deref(), Some("not known"));
    Ok(())
}

#[test]
fn a_text_with_nothing_under_it_is_listed_with_no_record() -> Res {
    let (l, got) = said_in_text(&[], "20:02", &[])?;
    let (title, t) = wrapped(&got)?;
    assert_eq!(t.text.as_deref(), Some("20:02 (not known)"));
    assert_eq!(class(t).as_deref(), Some(NOT_KNOWN_CLASS));
    assert_eq!(title.text.as_deref(), Some("not known: no record under it"));
    let st = l.statements().first().ok_or("no statement")?;
    assert!(!st.has_record() && st.mark == Basis::NotKnown);
    Ok(())
}

#[test]
fn the_mark_joins_a_class_already_there() -> Res {
    let (_, got) = said_in_text(&[(Attr::Class, Val::Str("nm"))], "quiet", &[worked()])?;
    let (_, t) = wrapped(&got)?;
    assert_eq!(class(t), Some(format!("nm {WORKED_OUT_CLASS}")));
    Ok(())
}

#[test]
fn the_class_goes_after_a_path_attribute() -> Res {
    let d = [
        Seg::M(1.0, 2.0),
        Seg::RelA(1.0, 1.0, 0.0, 0.0, 1.0, 2.0, 2.0),
        Seg::Z,
    ];
    let (_, got) = said_in_text(
        &[(Attr::D, Val::Path(&d)), (Attr::Y, Val::Num(9.0))],
        "abandoned",
        &[unknown()],
    )?;
    let (_, t) = wrapped(&got)?;
    assert_eq!(attr(t, "y"), Some(&Decoded::Num(9.0)));
    assert!(matches!(attr(t, "d"), Some(Decoded::Path(p)) if p.len() == 3));
    assert_eq!(class(t).as_deref(), Some(NOT_KNOWN_CLASS));
    Ok(())
}

#[test]
fn every_said_text_is_listed_in_order_inside_a_node() -> Res {
    let mut l = DrawList::default();
    l.begin_node(&NodeHead {
        key: "b:1".to_string(),
        kind: "box".to_string(),
        ..NodeHead::default()
    });
    l.open(Tag::G, &[(Attr::Class, Val::Str("card"))]);
    l.open(Tag::Rect, &[(Attr::Width, Val::Num(240.0))]);
    l.end();
    for (text, under) in [
        ("Kit build", vec![line(1)]),
        ("waits for you", vec![worked()]),
        ("12 min", Vec::new()),
    ] {
        l.open(Tag::Text, &[]);
        l.say(text, &under);
        l.end();
    }
    l.end();
    l.end();
    let got = l.decode(Layer::Nodes).map_err(|e| format!("{e:?}"))?;
    let node = got.first().ok_or("no node")?;
    let card = node.children.first().ok_or("no card")?;
    assert_eq!(card.children.len(), 4, "the rect and three wrapped texts");
    let texts = card
        .children
        .get(1..)
        .ok_or("no texts")?
        .iter()
        .map(|g| wrapped(std::slice::from_ref(g)).map(|(_, t)| t.text.clone()))
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(
        texts,
        vec![
            Some("Kit build".to_string()),
            Some("waits for you".to_string()),
            Some("12 min (not known)".to_string())
        ]
    );
    let listed: Vec<_> = l
        .statements()
        .iter()
        .map(|s| (s.text.as_str(), s.mark, s.has_record()))
        .collect();
    assert_eq!(
        listed,
        vec![
            ("Kit build", Basis::Recorded, true),
            ("waits for you", Basis::WorkedOut, true),
            ("12 min (not known)", Basis::NotKnown, false),
        ]
    );
    Ok(())
}

#[test]
fn a_frame_starts_with_no_statements() {
    let mut l = DrawList::default();
    l.open(Tag::Text, &[]);
    l.say("x", &[line(1)]);
    l.end();
    assert_eq!(l.statements().len(), 1);
    l.clear();
    assert!(l.statements().is_empty());
}

/// Says `text` about `session`'s `fact` in one `<text>`, and gives the decoded lines buffer.
fn said_about_in_text<T: Stated>(
    text: &str,
    under: &[Known<()>],
    session: &str,
    fact: &Known<T>,
) -> Result<(DrawList, Vec<Element>), String> {
    let mut l = DrawList::default();
    l.set_layer(Layer::Lines);
    l.open(Tag::Text, &[]);
    l.say_about(text, under, session, fact);
    l.end();
    let got = l.decode(Layer::Lines).map_err(|e| format!("{e:?}"))?;
    Ok((l, got))
}

#[test]
fn a_said_starter_carries_what_it_is_about() -> Res {
    let starter = Known::recorded(
        Starter::Session {
            id: "p1".to_string(),
        },
        Place::SessionLine {
            file: "c1.jsonl".to_string(),
            line: 1,
        },
    );
    let (l, _) = said_about_in_text("started by A1", &[], "c1", &starter)?;
    let st = l.statements().first().ok_or("nothing listed")?;
    let about = st.topic().ok_or("no about")?;
    assert_eq!(
        (about.session(), about.fact(), about.value(), st.mark),
        ("c1", Fact::Starter, Some("p1"), Basis::Recorded)
    );
    assert!(st.has_record(), "the starter's record lies under it");
    Ok(())
}

#[test]
fn a_status_not_known_is_said_with_no_value_and_its_mark() -> Res {
    let status: Known<Status> = Known::not_known(Why::NoRecord);
    let (l, got) = said_about_in_text("not known", &[line(2)], "h4", &status)?;
    let (_, t) = wrapped(&got)?;
    assert_eq!(
        class(t).as_deref(),
        Some(NOT_KNOWN_CLASS),
        "drawn as not known"
    );
    let st = l.statements().first().ok_or("nothing listed")?;
    let about = st.topic().ok_or("no about")?;
    assert_eq!(
        (about.session(), about.fact(), about.value(), st.mark),
        ("h4", Fact::Status, None, Basis::NotKnown),
        "a recorded fact beside it does not lift the gap, and no value is given"
    );
    Ok(())
}

#[test]
fn a_mark_that_is_not_text_is_listed_and_draws_nothing() -> Res {
    let mut l = DrawList::default();
    l.set_layer(Layer::Lines);
    let working = Known::worked_out(Status::Working, Rule::InATurn);
    l.say_by_mark(Statement::new("working", Vec::new()).about("w1", &working));
    assert!(
        l.decode(Layer::Lines)
            .map_err(|e| format!("{e:?}"))?
            .is_empty()
    );
    let st = l.statements().first().ok_or("nothing listed")?;
    assert_eq!(
        st.topic().and_then(About::value),
        Some("working"),
        "a status dot states the word"
    );
    assert_eq!(st.mark, Basis::WorkedOut);
    Ok(())
}

#[test]
fn said_is_what_is_drawn() {
    assert_eq!(text::said("Kit", Basis::Recorded), "Kit");
    assert_eq!(text::said("Kit", Basis::WorkedOut), "Kit");
    assert_eq!(text::said("Kit", Basis::NotKnown), "Kit (not known)");
    assert_eq!(text::said(" ", Basis::NotKnown), "not known");
}

#[test]
fn one_type_scale_readable_at_his_size() {
    let sizes: Vec<f64> = TextRole::ALL.iter().map(|r| r.size()).collect();
    assert!(
        sizes.iter().all(|&s| s >= 13.0),
        "no text under 13 px (N6, R-057)"
    );
    assert!(
        sizes.windows(2).all(|w| matches!(w, [a, b] if a < b)),
        "four sizes, smallest first (N9)"
    );
    assert!(TextRole::Body.size() >= 16.0, "body text 16 px (N6)");
}
