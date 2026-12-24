use std::fmt::Write;

pub fn escape_link_title(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '"' | '\\' | '<' => {
                result.push('\\');
                result.push(c);
            }
            _ => result.push(c),
        }
    }
    result
}

/// Escapes only the characters that would change meaning as Markdown, so the text stays clean
/// for readers such as LLMs: `snake_case`, `a*b` and `C:\path` are left alone.
pub fn escape_inline_text(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let space = |c: Option<char>| c.is_none_or(char::is_whitespace);
    // A delimiter can open or close emphasis unless it has spaces on both sides, or it is an
    // intraword `_`; escape such delimiters only when two of them could pair up.
    let flanking = |i: usize| {
        let prev = i.checked_sub(1).map(|p| chars[p]);
        let next = chars.get(i + 1).copied();
        !(space(prev) && space(next))
            && !(chars[i] == '_'
                && prev.is_some_and(char::is_alphanumeric)
                && next.is_some_and(char::is_alphanumeric))
    };
    let count = |c: char| {
        (0..chars.len())
            .filter(|&i| chars[i] == c && flanking(i))
            .count()
    };
    // Counted once up front: recounting per character is quadratic on long text.
    let (stars, unders) = (count('*') >= 2, count('_') >= 2);
    let mut result = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        let next = chars.get(i + 1).copied();
        let escape = match c {
            '[' | ']' => true,
            // Before whitespace too: callers trim it, and the backslash would then escape what follows.
            '\\' => next.is_none_or(|n| n.is_ascii_punctuation() || n.is_whitespace()),
            '*' => stars && flanking(i),
            '_' => unders && flanking(i),
            // Backticks and tildes can join with other nodes into a code span or fence and expose
            // HTML that was escaped: always escape.
            '`' | '~' => true,
            '<' => next.is_none_or(|n| n.is_ascii_alphabetic() || matches!(n, '/' | '!' | '?')),
            '&' => starts_entity(&chars[i + 1..]),
            _ => false,
        };
        if escape {
            result.push('\\');
        }
        result.push(c);
    }
    result
}

fn starts_entity(rest: &[char]) -> bool {
    let Some(semi) = rest.iter().take(34).position(|&c| c == ';') else {
        return false;
    };
    let body = &rest[..semi];
    match body {
        ['#', 'x' | 'X', hex @ ..] => {
            (1..=6).contains(&hex.len()) && hex.iter().all(char::is_ascii_hexdigit)
        }
        ['#', dec @ ..] => (1..=7).contains(&dec.len()) && dec.iter().all(char::is_ascii_digit),
        [first, rest @ ..] => {
            first.is_ascii_alphabetic() && rest.iter().all(char::is_ascii_alphanumeric)
        }
        [] => false,
    }
}

/// Escapes a block marker at the start of a line: an ATX heading, a quote, a bullet, an
/// ordered-list number, or a thematic break or setext underline.
pub fn escape_line_start(text: &str) -> String {
    let start = text.len() - text.trim_start().len();
    let (lead, body) = text.split_at(start);
    let bytes = body.as_bytes();
    let ends_marker = |n: usize| bytes.get(n).is_none_or(|b| *b == b' ' || *b == b'\t');

    let hashes = bytes.iter().take_while(|b| **b == b'#').count();
    let rule: Vec<char> = body.chars().filter(|c| !c.is_whitespace()).collect();
    // `=` underlines a setext heading at any length; the others need three for a break.
    let is_rule = rule.first().is_some_and(|&m| {
        rule.iter().all(|&c| c == m)
            && (m == '=' || (rule.len() >= 3 && matches!(m, '-' | '*' | '_')))
    });
    let marker = match bytes.first() {
        Some(b'#') => (1..=6).contains(&hashes) && ends_marker(hashes),
        Some(b'>') => true,
        Some(b'-' | b'+' | b'*') => ends_marker(1) || is_rule,
        Some(b'_' | b'=') => is_rule,
        _ => false,
    };
    if marker {
        return format!("{lead}\\{body}");
    }
    let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if (1..=9).contains(&digits)
        && matches!(bytes.get(digits), Some(b'.' | b')'))
        && ends_marker(digits + 1)
    {
        return format!("{lead}{}\\{}", &body[..digits], &body[digits..]);
    }
    text.to_string()
}

pub fn escape_image_alt(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '[' | ']' | '\\') {
            result.push('\\');
        }
        result.push(c);
    }
    result
}

pub fn escape_link_destination(url: &str) -> String {
    let mut result = String::with_capacity(url.len());
    for c in url.chars() {
        match c {
            '(' => result.push_str("%28"),
            ')' => result.push_str("%29"),
            ' ' => result.push_str("%20"),
            '<' => result.push_str("%3C"),
            '>' => result.push_str("%3E"),
            '\\' => result.push_str("%5C"),
            c if c.is_ascii_control() => write!(result, "%{:02X}", c as u32).unwrap(),
            _ => result.push(c),
        }
    }
    result
}

pub fn backtick_delimiter_len(code: &str) -> usize {
    let mut max_run = 0;
    let mut current_run = 0;

    for c in code.chars() {
        if c == '`' {
            current_run += 1;
            max_run = max_run.max(current_run);
        } else {
            current_run = 0;
        }
    }

    if max_run == 0 { 1 } else { max_run + 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_link_title() {
        assert_eq!(escape_link_title(r#"Hello "World""#), r#"Hello \"World\""#);
        assert_eq!(escape_link_title(r"path\to\file"), r"path\\to\\file");
    }

    #[test]
    fn test_escape_link_destination() {
        assert_eq!(
            escape_link_destination("url (with parens)"),
            "url%20%28with%20parens%29"
        );
    }

    #[test]
    fn test_backtick_delimiter_len() {
        assert_eq!(backtick_delimiter_len("no backticks"), 1);
        assert_eq!(backtick_delimiter_len("one ` backtick"), 2);
        assert_eq!(backtick_delimiter_len("two `` backticks"), 3);
        assert_eq!(backtick_delimiter_len("```"), 4);
    }

    #[test]
    fn test_escape_link_destination_encodes_angle_brackets_backslash_and_controls() {
        assert_eq!(escape_link_destination("a<b>c"), "a%3Cb%3Ec");
        assert_eq!(escape_link_destination("a\\b"), "a%5Cb");
        assert_eq!(escape_link_destination("a\nb\rc\td"), "a%0Ab%0Dc%09d");
        assert_eq!(escape_link_destination("a\u{7f}b"), "a%7Fb");
        assert_eq!(
            escape_link_destination("https://example.com/\u{4e2d}"),
            "https://example.com/\u{4e2d}"
        );
    }

    #[test]
    fn test_escape_image_alt() {
        assert_eq!(escape_image_alt("plain alt"), "plain alt");
        assert_eq!(escape_image_alt("a](x)[b"), r"a\](x)\[b");
        assert_eq!(escape_image_alt(r"back\slash"), r"back\\slash");
    }

    #[test]
    fn test_escape_inline_text() {
        assert_eq!(
            escape_inline_text("plain 1 < 2 > 0 *a* _b_ # c a*b"),
            r"plain 1 < 2 > 0 \*a\* \_b\_ # c a\*b"
        );
        assert_eq!(escape_inline_text(r"a\b [c] d"), r"a\b \[c\] d");
        assert_eq!(escape_inline_text(r"a\* b\"), r"a\\* b\\");
        assert_eq!(
            escape_inline_text("<a> </a> <!-- <?x"),
            r"\<a> \</a> \<!-- \<?x"
        );
        assert_eq!(escape_inline_text("ends with <"), r"ends with \<");
        assert_eq!(
            escape_inline_text("&#x41; &#xZZ; &#12; &; &a-b; & x;"),
            r"\&#x41; &#xZZ; \&#12; &; &a-b; & x;"
        );
    }
}
