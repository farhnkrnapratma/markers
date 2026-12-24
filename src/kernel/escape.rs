//! Byte-level escaping of text, link parts and code delimiters.
//!
//! Proven in `proofs/Markers/Escape.lean`. Every rule that decides whether a byte is escaped
//! looks only at ASCII bytes, which never occur inside a multi-byte UTF-8 sequence, so working
//! on bytes gives the same result as working on characters, and valid UTF-8 stays valid.

/// ASCII punctuation, the bytes a Markdown backslash escape applies to.
pub fn is_punct(byte: u8) -> bool {
    (33 <= byte && byte <= 47)
        || (58 <= byte && byte <= 64)
        || (91 <= byte && byte <= 96)
        || (123 <= byte && byte <= 126)
}

/// ASCII whitespace as `char::is_whitespace` sees it: tab, line feed, vertical tab, form feed,
/// carriage return and space.
pub fn is_space(byte: u8) -> bool {
    (9 <= byte && byte <= 13) || byte == 32
}

pub fn is_title_special(byte: u8) -> bool {
    byte == b'"' || byte == b'\\' || byte == b'<'
}

/// A link title for `"..."`: `"`, `\` and `<` get a backslash.
pub fn link_title(text: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if is_title_special(text[i]) {
            out.push(b'\\');
        }
        out.push(text[i]);
        i += 1;
    }
    out
}

pub fn is_alt_special(byte: u8) -> bool {
    byte == b'[' || byte == b']' || byte == b'\\'
}

/// Image alt text for `![...]`: `[`, `]` and `\` get a backslash.
pub fn image_alt(text: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < text.len() {
        if is_alt_special(text[i]) {
            out.push(b'\\');
        }
        out.push(text[i]);
        i += 1;
    }
    out
}

/// An HTML attribute value for `"..."`: `&`, `"`, `<` and `>` become entities.
pub fn html_attribute(text: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let byte = text[i];
        if byte == b'&' {
            out.push(b'&');
            out.push(b'a');
            out.push(b'm');
            out.push(b'p');
            out.push(b';');
        } else if byte == b'"' {
            out.push(b'&');
            out.push(b'q');
            out.push(b'u');
            out.push(b'o');
            out.push(b't');
            out.push(b';');
        } else if byte == b'<' {
            out.push(b'&');
            out.push(b'l');
            out.push(b't');
            out.push(b';');
        } else if byte == b'>' {
            out.push(b'&');
            out.push(b'g');
            out.push(b't');
            out.push(b';');
        } else {
            out.push(byte);
        }
        i += 1;
    }
    out
}

/// Bytes a link destination must not hold raw: space, controls, DEL, parentheses, `<`, `>`
/// and `\`.
pub fn is_url_special(byte: u8) -> bool {
    byte <= 32
        || byte == 127
        || byte == b'('
        || byte == b')'
        || byte == b'<'
        || byte == b'>'
        || byte == b'\\'
}

pub fn hex_digit(n: u8) -> u8 {
    if n < 10 { b'0' + n } else { b'A' + (n - 10) }
}

/// A link destination for `(...)`: special bytes become `%XX` with upper-case hex.
pub fn link_destination(url: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < url.len() {
        let byte = url[i];
        if is_url_special(byte) {
            out.push(b'%');
            out.push(hex_digit(byte / 16));
            out.push(hex_digit(byte % 16));
        } else {
            out.push(byte);
        }
        i += 1;
    }
    out
}

/// The length of a code delimiter made of `byte`: at least `min`, and longer than every run of
/// `byte` in `code`, so the code cannot close it early.
pub fn delimiter_len(code: &[u8], byte: u8, min: usize) -> usize {
    let mut longest = 0;
    let mut run = 0;
    let mut i = 0;
    while i < code.len() {
        if code[i] == byte {
            run += 1;
            if run > longest {
                longest = run;
            }
        } else {
            run = 0;
        }
        i += 1;
    }
    if longest + 1 > min { longest + 1 } else { min }
}

/// Whether inline text escapes `text[i]` whatever its context: brackets, backticks and tildes
/// always; `\` before punctuation, whitespace or the end; `<` where it could open HTML or an
/// autolink.
pub fn must_escape(text: &[u8], i: usize) -> bool {
    let byte = text[i];
    let last = i + 1 >= text.len();
    if byte == b'[' || byte == b']' || byte == b'`' || byte == b'~' {
        true
    } else if byte == b'\\' {
        last || is_punct(text[i + 1]) || is_space(text[i + 1])
    } else if byte == b'<' {
        last || {
            let next = text[i + 1];
            (b'a' <= next && next <= b'z')
                || (b'A' <= next && next <= b'Z')
                || next == b'/'
                || next == b'!'
                || next == b'?'
        }
    } else {
        false
    }
}

/// Inline text with a backslash before every byte `must_escape` picks, and before every
/// punctuation byte that `mask` marks. The mask carries the rules that need context beyond
/// ASCII (emphasis flanking, entities); it can only add escapes.
pub fn inline_text(text: &[u8], mask: &[bool]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let marked = i < mask.len() && mask[i] && is_punct(text[i]);
        if marked || must_escape(text, i) {
            out.push(b'\\');
        }
        out.push(text[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_only_marks_punctuation() {
        assert_eq!(inline_text(b"a*b", &[true, true, true]), b"a\\*b");
        assert_eq!(inline_text(b"a*", &[]), b"a*");
        assert_eq!(inline_text(b"\\x<1<a", &[]), b"\\x<1\\<a");
    }

    #[test]
    fn delimiters_outgrow_runs() {
        assert_eq!(delimiter_len(b"~~ ~~~~", b'~', 3), 5);
        assert_eq!(delimiter_len(b"``", b'~', 3), 3);
    }
}
