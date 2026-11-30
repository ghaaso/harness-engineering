//! `countFigures` of `owner-report.mjs`: the numbers in a text, a date or a clock time counted once, links left
//! out. Each of its expressions is a hand matcher written from the expression and its backtracking.

use super::labels::url;
use super::scan::{
    add, at, at_is, before_is, boundary, chars, is_word, lit, matches, replace, run,
};

/// True when the characters from `i` on are `n` digits.
fn digits(s: &[char], i: usize, n: usize) -> bool {
    (0..n).all(|k| at_is(s, add(i, k), |c| c.is_ascii_digit()))
}

/// `\d{1,2}:` at `i`: where the minutes start.
fn hour(s: &[char], i: usize) -> Option<usize> {
    if digits(s, i, 2) && at(s, add(i, 2)) == Some(':') {
        Some(add(i, 3))
    } else if digits(s, i, 1) && at(s, add(i, 1)) == Some(':') {
        Some(add(i, 2))
    } else {
        None
    }
}

/// `(?::\d{2})?` after the minutes ending at `m`: the ends to try, the greedy one first.
fn seconds(s: &[char], m: usize) -> Vec<usize> {
    if at(s, m) == Some(':') && digits(s, add(m, 1), 2) {
        vec![add(m, 3), m]
    } else {
        vec![m]
    }
}

/// `\b\d{4}-\d{2}-\d{2}(?:[T ]\d{1,2}:\d{2}(?::\d{2})?Z?)?\b`.
fn date(s: &[char], i: usize) -> Option<usize> {
    let shape = boundary(s, i)
        && digits(s, i, 4)
        && at(s, add(i, 4)) == Some('-')
        && digits(s, add(i, 5), 2)
        && at(s, add(i, 7)) == Some('-')
        && digits(s, add(i, 8), 2);
    if !shape {
        return None;
    }
    let day = add(i, 10);
    let mut ends = Vec::new();
    if at_is(s, day, |c| c == 'T' || c == ' ')
        && let Some(m) = hour(s, add(day, 1)).filter(|m| digits(s, *m, 2))
    {
        for e in seconds(s, add(m, 2)) {
            if at(s, e) == Some('Z') {
                ends.push(add(e, 1));
            }
            ends.push(e);
        }
    }
    ends.push(day);
    ends.into_iter().find(|e| boundary(s, *e))
}

/// `\b\d{1,2}:\d{2}(?::\d{2})?\b`.
fn clock(s: &[char], i: usize) -> Option<usize> {
    if !boundary(s, i) {
        return None;
    }
    let m = hour(s, i).filter(|m| digits(s, *m, 2))?;
    seconds(s, add(m, 2)).into_iter().find(|e| boundary(s, *e))
}

/// `(?<![\w.])\d+(?:[.,]\d+)*(?![\w])`: the groups are taken whole; when a word character follows, the last group
/// is given back (a separator then follows, which passes), and with no group there is no match.
fn number(s: &[char], i: usize) -> Option<usize> {
    if before_is(s, i, |c| is_word(c) || c == '.') || !at_is(s, i, |c| c.is_ascii_digit()) {
        return None;
    }
    let digit = |c: char| c.is_ascii_digit();
    let mut e = run(s, i, digit);
    let mut ends = vec![e];
    while at_is(s, e, |c| c == '.' || c == ',') && at_is(s, add(e, 1), digit) {
        e = run(s, add(e, 1), digit);
        ends.push(e);
    }
    if !at_is(s, e, is_word) {
        return Some(e);
    }
    ends.len().checked_sub(2).and_then(|k| ends.get(k)).copied()
}

/// `countFigures(s)`: the numbers left once links are removed and each date and clock time is one `" D "`, plus the
/// count of `" D "` in that text.
#[must_use]
pub fn count_figures(s: &str) -> usize {
    if s.is_empty() {
        return 0;
    }
    let mark = |_: &[char]| " D ".to_owned();
    let s = replace(&chars(s), url, |_| " ".to_owned());
    let s = replace(&s, date, mark);
    let s = replace(&s, clock, mark);
    let numbers = matches(&s, number).len();
    let marks = matches(&s, |s, i| lit(s, i, " D ", false)).len();
    numbers.saturating_add(marks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_of_2026_11_23_holds_five_figures() {
        let s = "Both approved jobs are done and the results page is published: seven replays (64.2 M of the 87 M cap) and all 14 unread keys (255.6 M of the 600 M cap). Nothing is committed in this repository: my id script wrote three journal lines under ids already in use, and the commit check refuses them.\napprove: remove my three void duplicate-id journal lines, then commit this round's files?";
        assert_eq!(count_figures(s), 5);
    }

    #[test]
    fn a_date_with_its_time_and_a_clock_time_count_once_each() {
        assert_eq!(
            count_figures("On 2026-11-24T14:52:07Z and at 9:05, then 2026-11-24 14:52."),
            3
        );
    }

    #[test]
    fn a_number_glued_to_a_word_gives_back_its_last_group() {
        assert_eq!(count_figures("1.5M and 12M and 1,5x"), 2);
    }

    #[test]
    fn a_link_holds_no_figures() {
        assert_eq!(count_figures("see https://x.org/a/12/34"), 0);
    }
}
