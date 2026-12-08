//! The loose match behind Find (picture 08; R-099): each word he typed is matched to the closest word of a session's
//! title, first message and last report. A word counts in full when it is the same, a little less when the word starts
//! with it, and less again when one or two letters are wrong; a title counts most. The same rule serves every
//! session's texts; it holds nothing of one repository.

/// One text of a session that the words are matched to.
#[derive(Debug, Clone, Copy)]
pub struct Field<'a> {
    /// What the text is called in the "why" ("its last report").
    pub label: &'a str,
    /// How much a match in it counts.
    pub weight: f64,
    pub text: &'a str,
}

/// The closest word of one field to one typed word.
#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    /// The index of the field in the list given.
    pub field: usize,
    /// The word of the text.
    pub word: String,
    /// The word he typed.
    pub token: String,
    /// Its weight times how close the word is.
    pub score: f64,
}

/// What the words scored against one session.
#[derive(Debug, Clone, PartialEq)]
pub struct Scored {
    pub total: f64,
    /// One match for each typed word that matched anything, in the order typed.
    pub matches: Vec<Match>,
}

/// The words of a text: letters, digits and `+`, lower case.
#[must_use]
pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '+'))
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

/// How many single-letter changes turn `a` into `b`.
fn distance(a: &[char], b: &[char]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i.saturating_add(1)];
        for (cb, w) in b.iter().zip(prev.windows(2)) {
            let (Some(&diag), Some(&up), Some(&left)) = (w.first(), w.get(1), cur.last()) else {
                continue;
            };
            let sub = diag.saturating_add(usize::from(ca != cb));
            cur.push(sub.min(up.saturating_add(1)).min(left.saturating_add(1)));
        }
        prev = cur;
    }
    prev.last().copied().unwrap_or(0)
}

/// How close `word` is to the typed `token`: 1 the same, 0.8 it starts with the token (a token of four letters or
/// more), 0.6 one letter wrong (two for a token of seven or more), else 0.
#[must_use]
pub fn closeness(token: &str, word: &str) -> f64 {
    if word == token {
        return 1.0;
    }
    let t: Vec<char> = token.chars().collect();
    let w: Vec<char> = word.chars().collect();
    if t.len() >= 4 && word.starts_with(token) {
        return 0.8;
    }
    let allowed = if t.len() >= 7 { 2 } else { 1 };
    if t.len() >= 5 && t.len().abs_diff(w.len()) <= 2 && distance(&t, &w) <= allowed {
        return 0.6;
    }
    0.0
}

/// The words `tokens` score against `fields`. A word is credited to the one place it matches best (the first on a tie).
#[must_use]
pub fn score(tokens: &[String], fields: &[Field<'_>]) -> Scored {
    let field_words: Vec<Vec<String>> = fields.iter().map(|f| unique(words(f.text))).collect();
    let mut matches = Vec::new();
    let mut total = 0.0;
    for token in tokens {
        let mut best: Option<Match> = None;
        for (i, (f, ws)) in fields.iter().zip(&field_words).enumerate() {
            for w in ws {
                let m = closeness(token, w) * f.weight;
                if m > 0.0 && best.as_ref().is_none_or(|b| m > b.score) {
                    best = Some(Match {
                        field: i,
                        word: w.clone(),
                        token: token.clone(),
                        score: m,
                    });
                }
            }
        }
        if let Some(b) = best {
            total += b.score;
            matches.push(b);
        }
    }
    Scored { total, matches }
}

fn unique(list: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in list {
        if !out.contains(&w) {
            out.push(w);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f<'a>(label: &'a str, weight: f64, text: &'a str) -> Field<'a> {
        Field {
            label,
            weight,
            text,
        }
    }

    #[test]
    fn the_same_word_a_longer_word_and_a_misspelt_word_count_by_how_close_they_are() {
        assert!((closeness("texts", "texts") - 1.0).abs() < 1e-9);
        assert!((closeness("gene", "genetics") - 0.8).abs() < 1e-9);
        assert!((closeness("genetcs", "genetics") - 0.6).abs() < 1e-9);
        assert!(
            closeness("gen", "genetics") < 1e-9,
            "three letters is not a start"
        );
        assert!(
            closeness("text", "test") < 1e-9,
            "a short word is not matched loosely"
        );
    }

    #[test]
    fn two_letters_wrong_pass_only_for_a_word_of_seven_or_more() {
        assert!((closeness("genetcs", "genetix") - 0.6).abs() < 1e-9);
        assert!(closeness("texts", "tixes") < 1e-9);
    }

    #[test]
    fn a_word_goes_to_the_place_it_counts_most_in() {
        let fields = [
            f("title", 3.0, "Lost genetics"),
            f("its last report", 1.0, "texts"),
        ];
        let tokens = words("lost genetcs texts");
        let s = score(&tokens, &fields);
        let got: Vec<(usize, &str)> = s
            .matches
            .iter()
            .map(|m| (m.field, m.word.as_str()))
            .collect();
        assert_eq!(got, [(0, "lost"), (0, "genetics"), (1, "texts")]);
        assert!((s.total - (3.0 + 1.8 + 1.0)).abs() < 1e-9);
    }

    #[test]
    fn non_ascii_words_are_words() {
        assert_eq!(words("Génétique, café+"), ["génétique", "café+"]);
    }
}
