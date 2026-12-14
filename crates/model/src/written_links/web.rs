//! HTTP links shared by mail signatures and event notes.

use crate::work::scanned;

/// Maximum number of distinct web addresses returned for one text.
pub(crate) const MAX_LINKS: usize = 20;

/// The web addresses in a text, once each and in order: written out, or as the `[1]: https://…`
/// footnotes an HTML body's links become when it's made text (a Teams invitation's "Join the
/// meeting now"). Only `http` and `https`; a sentence's closing punctuation isn't part of one.
pub fn links_in(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let lower = text.to_ascii_lowercase();
    let mut at = 0;
    while out.len() < MAX_LINKS {
        // Each `http` found once, left to right: a link where `://` or `s://` follows. (Both
        // schemes searched for from each went over the rest of the text again for every address
        // not kept.)
        let Some(start) = lower.get(at..).and_then(|r| scanned(r, r.find("http"))).map(|i| at + i) else { break };
        let scheme = lower.get(start + 4..).unwrap_or("");
        if !scheme.starts_with("://") && !scheme.starts_with("s://") {
            at = start + 4;
            continue;
        }
        let rest = text.get(start..).unwrap_or("");
        let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '[' | ']' | '{' | '}' | '|'));
        let len = scanned(rest, end).unwrap_or(rest.len());
        let mut link = rest.get(..len).unwrap_or("");
        // Closing punctuation, and closing brackets the link didn't open (its brackets counted
        // once: counted again for each one, a run of them was quadratic).
        let opened = count_of(link, '(');
        let mut closed = count_of(link, ')');
        loop {
            crate::work::steps(1);
            let trimmed = link.trim_end_matches(['.', ',', ';', ':', '!', '?']);
            let trimmed = if trimmed.ends_with(')') && opened < closed {
                closed -= 1;
                trimmed.get(..trimmed.len() - 1).unwrap_or(trimmed)
            } else {
                trimmed
            };
            if trimmed.len() == link.len() {
                break;
            }
            link = trimmed;
        }
        at = start + len.max(1);
        let host_ok = link.split_once("://").is_some_and(|(_, r)| r.split(['/', '?', '#']).next().is_some_and(|h| h.contains('.') && h.len() < 256));
        if host_ok && link.len() <= 4096 && !out.iter().any(|l| l == link) {
            out.push(link.to_string());
        }
    }
    out
}

/// How many `c` are in `s`, the bytes looked through counted.
fn count_of(s: &str, c: char) -> usize {
    crate::work::steps(s.len());
    s.matches(c).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_links_preserve_order_and_balanced_parentheses() {
        let text = "Zoë (https://example.org/a(b)). https://example.org/a(b) <http://mail.example.org>";
        assert_eq!(links_in(text), ["https://example.org/a(b)", "http://mail.example.org"]);
    }
}
