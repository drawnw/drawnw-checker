//! Detecting comments.
//!
//! The YAML parser skips comments, so they are found here: a `#` that is outside every scalar
//! and is at the start of a line or follows whitespace starts a comment (YAML 1.2 §6.6).

use saphyr_parser::ScalarStyle;

use crate::load::ScalarRange;

/// Returns `true` if `src` contains at least one comment.
///
/// `scalars` must list every scalar in `src` (as recorded while loading it).
pub(crate) fn has_comments(src: &str, scalars: &[ScalarRange]) -> bool {
    let chars: Vec<char> = src.chars().collect();
    let mut skip: Vec<(usize, usize)> = scalars
        .iter()
        .map(|s| written_range(&chars, s))
        .filter(|(start, end)| start < end)
        .collect();
    skip.sort_unstable();

    let mut next = skip.iter().peekable();
    let mut i = 0;
    while i < chars.len() {
        while next.peek().is_some_and(|(_, end)| *end <= i) {
            next.next();
        }
        if let Some((start, end)) = next.peek() {
            if *start <= i {
                i = *end;
                continue;
            }
        }
        if chars[i] == '#' && (i == 0 || matches!(chars[i - 1], ' ' | '\t' | '\n' | '\r')) {
            return true;
        }
        i += 1;
    }
    false
}

/// The characters that belong to the scalar's content, where a `#` cannot start a comment.
fn written_range(chars: &[char], s: &ScalarRange) -> (usize, usize) {
    let end = s.end.min(chars.len());
    match s.style {
        ScalarStyle::Plain => (s.start, end),
        ScalarStyle::DoubleQuoted => (s.start, closing_double_quote(chars, s.start)),
        ScalarStyle::SingleQuoted => (s.start, closing_single_quote(chars, s.start)),
        // The header line (`|`, `>`, indicators) may carry a comment; the content lines may not.
        ScalarStyle::Literal | ScalarStyle::Folded => {
            let content = chars[s.start..end]
                .iter()
                .position(|&c| c == '\n')
                .map_or(end, |n| s.start + n + 1);
            (content, end)
        }
    }
}

/// Index just past the `"` that closes the double-quoted scalar opened at `start`.
fn closing_double_quote(chars: &[char], start: usize) -> usize {
    let mut j = start + 1;
    while j < chars.len() {
        match chars[j] {
            '\\' => j += 2,
            '"' => return j + 1,
            _ => j += 1,
        }
    }
    chars.len()
}

/// Index just past the `'` that closes the single-quoted scalar opened at `start` (`''` is an escaped quote).
fn closing_single_quote(chars: &[char], start: usize) -> usize {
    let mut j = start + 1;
    while j < chars.len() {
        if chars[j] == '\'' {
            if chars.get(j + 1) == Some(&'\'') {
                j += 2;
                continue;
            }
            return j + 1;
        }
        j += 1;
    }
    chars.len()
}
