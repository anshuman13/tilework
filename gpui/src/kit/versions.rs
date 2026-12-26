// Two versions of a text side by side, with what differs marked.
use std::ops::Range;

use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::colours::Colors;
use crate::hooks::hooks;
use crate::tokens;

// The least width of a version before the other one goes below it.
const LEAST_W: Pixels = px(200.);
// Texts with more pairs of words than this are only compared from both ends.
const MOST_PAIRS: usize = 250_000;

// The places of the words of a text, and of each sign and space between them.
fn words(text: &str) -> Vec<Range<usize>> {
    let mut words: Vec<Range<usize>> = vec![];
    let mut in_word = false;
    for (at, letter) in text.char_indices() {
        let end = at + letter.len_utf8();
        let part = letter.is_alphanumeric();
        match words.last_mut() {
            Some(last) if part && in_word => last.end = end,
            _ => words.push(at..end),
        }
        in_word = part;
    }
    words
}

fn joined(places: impl Iterator<Item = Range<usize>>) -> Vec<Range<usize>> {
    places.fold(vec![], |mut all: Vec<Range<usize>>, place| {
        match all.last_mut() {
            Some(last) if last.end == place.start => last.end = place.end,
            _ => all.push(place),
        }
        all
    })
}

// What only `a` has and what only `b` has.
fn differences(a: &str, b: &str) -> (Vec<Range<usize>>, Vec<Range<usize>>) {
    let (in_a, in_b) = (words(a), words(b));
    let same = |i: usize, j: usize| a[in_a[i].clone()] == b[in_b[j].clone()];
    let short = in_a.len().min(in_b.len());
    let start = (0..short).take_while(|i| same(*i, *i)).count();
    let end = (0..short - start)
        .take_while(|i| same(in_a.len() - 1 - i, in_b.len() - 1 - i))
        .count();
    let (wide, high) = (in_a.len() - start - end, in_b.len() - start - end);
    let (mut own_a, mut own_b) = (vec![true; wide], vec![true; high]);
    if wide * high <= MOST_PAIRS {
        // How many words the rests of both have in common, from each pair on.
        let mut common = vec![vec![0_usize; high + 1]; wide + 1];
        for i in (0..wide).rev() {
            for j in (0..high).rev() {
                common[i][j] = if same(start + i, start + j) {
                    common[i + 1][j + 1] + 1
                } else {
                    common[i + 1][j].max(common[i][j + 1])
                };
            }
        }
        let (mut i, mut j) = (0, 0);
        while i < wide && j < high {
            if same(start + i, start + j) {
                (own_a[i], own_b[j]) = (false, false);
                (i, j) = (i + 1, j + 1);
            } else if common[i + 1][j] >= common[i][j + 1] {
                i += 1;
            } else {
                j += 1;
            }
        }
    }
    let left = |words: &[Range<usize>], own: &[bool]| {
        let own = own.iter().enumerate().filter(|(_, own)| **own);
        joined(own.map(|(i, _)| words[start + i].clone()))
    };
    (left(&in_a, &own_a), left(&in_b, &own_b))
}

/// Two versions of a text beside each other, below each other in a narrow page, with the words that differ marked. Each has
/// a line over it that says where it is from. For a text that was changed in two places, put the choice under it.
///
/// ```
/// # use gpui_kit::*;
/// # use tilework_gpui::*;
/// # fn example(c: &Colors) -> impl IntoElement {
/// let here = ("Here, now", "Call before noon");
/// let there = ("On the phone, 14:02", "Call after lunch");
/// kit::versions(here, there, c)
/// # }
/// ```
pub fn versions(one: (&str, &str), other: (&str, &str), c: &Colors) -> Div {
    let (in_one, in_other) = differences(one.1, other.1);
    let side = |(from, text): (&str, &str), marks: Vec<Range<usize>>| {
        let mark = HighlightStyle {
            background_color: Some(c.selection),
            ..Default::default()
        };
        let body = if text.trim().is_empty() {
            div().text_color(c.fg_muted).child(hooks().strings.no_text)
        } else {
            let marks = marks.into_iter().map(|place| (place, mark));
            div().child(StyledText::new(text.to_owned()).with_highlights(marks))
        };
        div()
            .flex_1()
            .min_w(LEAST_W)
            .flex()
            .flex_col()
            .gap(tokens::SPACE_4)
            .p(tokens::SPACE_12)
            .border_1()
            .border_color(c.border_card)
            .rounded(tokens::R_CONTROL)
            .child(
                div()
                    .text_size(tokens::TEXT_SMALL)
                    .text_color(c.fg_muted)
                    .child(from.to_owned()),
            )
            .child(body)
    };
    div()
        .flex()
        .flex_wrap()
        .gap(tokens::SPACE_12)
        .text_size(tokens::TEXT_BODY)
        .font_weight(FontWeight::NORMAL)
        .child(side(one, in_one))
        .child(side(other, in_other))
}

#[cfg(test)]
mod tests {
    use super::differences;

    #[test]
    fn only_the_words_that_differ_are_marked() {
        let cases: [(&str, &str, &[&str], &[&str]); 5] = [
            ("Call before noon", "Call after noon", &["before"], &["after"]),
            ("Milk and eggs", "Milk, bread and eggs", &[], &[", bread"]),
            ("one two three", "two three four", &["one "], &[" four"]),
            ("Same", "Same", &[], &[]),
            ("", "Blåbær", &[], &["Blåbær"]),
        ];
        for (a, b, own_a, own_b) in cases {
            let (in_a, in_b) = differences(a, b);
            let cut = |text: &'static str, places: Vec<std::ops::Range<usize>>| -> Vec<&str> {
                places.into_iter().map(|p| &text[p]).collect()
            };
            assert_eq!(cut(a, in_a), own_a, "{a} / {b}");
            assert_eq!(cut(b, in_b), own_b, "{a} / {b}");
        }
    }
}
