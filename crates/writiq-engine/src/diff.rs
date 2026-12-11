//! Word-level differences between a text and its rewrite, grouped into changes the writer can
//! accept or reject one by one.

use serde::{Deserialize, Serialize};
use similar::{Algorithm, ChangeTag, TextDiff};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Segment {
    /// Text common to both versions.
    Same { text: String },
    /// A change: `old` is replaced by `new` (either may be empty).
    Change { id: usize, old: String, new: String },
}

/// Diff `old` and `new` by words. Changes separated only by whitespace are merged so that the
/// writer sees "the cat → a dog" as one change rather than two.
pub fn diff_words(old: &str, new: &str) -> Vec<Segment> {
    let diff = TextDiff::configure().algorithm(Algorithm::Patience).diff_words(old, new);
    let mut raw: Vec<(ChangeTag, String)> = Vec::new();
    for change in diff.iter_all_changes() {
        let tag = change.tag();
        let value = change.value().to_string();
        match raw.last_mut() {
            Some((t, v)) if *t == tag => v.push_str(&value),
            _ => raw.push((tag, value)),
        }
    }

    // Build segments, merging delete/insert runs.
    let mut segs: Vec<Segment> = Vec::new();
    let mut pending_old = String::new();
    let mut pending_new = String::new();
    let flush = |segs: &mut Vec<Segment>, o: &mut String, n: &mut String| {
        if !o.is_empty() || !n.is_empty() {
            segs.push(Segment::Change { id: 0, old: std::mem::take(o), new: std::mem::take(n) });
        }
    };
    let mut i = 0;
    while i < raw.len() {
        let (tag, value) = &raw[i];
        match tag {
            ChangeTag::Delete => pending_old.push_str(value),
            ChangeTag::Insert => pending_new.push_str(value),
            ChangeTag::Equal => {
                let whitespace_only = value.chars().all(char::is_whitespace);
                let between_changes = (!pending_old.is_empty() || !pending_new.is_empty())
                    && raw.get(i + 1).is_some_and(|(t, _)| *t != ChangeTag::Equal);
                if whitespace_only && between_changes {
                    pending_old.push_str(value);
                    pending_new.push_str(value);
                } else {
                    flush(&mut segs, &mut pending_old, &mut pending_new);
                    segs.push(Segment::Same { text: value.clone() });
                }
            }
        }
        i += 1;
    }
    flush(&mut segs, &mut pending_old, &mut pending_new);

    // Merge adjacent Same segments and number the changes.
    let mut out: Vec<Segment> = Vec::new();
    let mut next_id = 0;
    for s in segs {
        match (out.last_mut(), s) {
            (Some(Segment::Same { text }), Segment::Same { text: t }) => text.push_str(&t),
            (_, Segment::Change { old, new, .. }) => {
                out.push(Segment::Change { id: next_id, old, new });
                next_id += 1;
            }
            (_, s) => out.push(s),
        }
    }
    out
}

/// Rebuild a text, taking the new version of the changes in `accepted` and the old version of
/// the rest.
pub fn apply(segments: &[Segment], accepted: &[usize]) -> String {
    let mut out = String::new();
    for s in segments {
        match s {
            Segment::Same { text } => out.push_str(text),
            Segment::Change { id, old, new } => {
                out.push_str(if accepted.contains(id) { new } else { old });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn changes(s: &[Segment]) -> Vec<(String, String)> {
        s.iter()
            .filter_map(|x| match x {
                Segment::Change { old, new, .. } => Some((old.clone(), new.clone())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn groups_adjacent_word_changes() {
        let s = diff_words("the cat sat on the mat", "a dog sat on the mat");
        assert_eq!(changes(&s), vec![("the cat".to_string(), "a dog".to_string())]);
    }

    #[test]
    fn apply_round_trips() {
        let old = "I has went to the store yesterday.";
        let new = "I went to the store yesterday.";
        let s = diff_words(old, new);
        let all: Vec<usize> = (0..s.len()).collect();
        assert_eq!(apply(&s, &all), new);
        assert_eq!(apply(&s, &[]), old);
    }

    #[test]
    fn partial_acceptance() {
        let old = "Their going to discuss about it tomorow.";
        let new = "They're going to discuss it tomorrow.";
        let s = diff_words(old, new);
        let n = changes(&s).len();
        assert!(n >= 2);
        let first_only = apply(&s, &[0]);
        assert!(first_only.starts_with("They're going"));
        assert!(first_only.contains("tomorow"));
    }
}
