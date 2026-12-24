pub fn has_unsafe_scheme(url: &str) -> bool {
    let head: String = url
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .skip_while(|c| c.is_ascii_control() || *c == ' ')
        .take(11)
        .collect::<String>()
        .to_ascii_lowercase();
    head.starts_with("javascript:")
        || head.starts_with("vbscript:")
        || head.starts_with("data:")
        || head.starts_with("file:")
        || head.starts_with("blob:")
}

/// Splits an absolute `scheme://authority` URL into (scheme, authority, path, query).
fn split_base(base: &str) -> Option<(&str, &str, &str, Option<&str>)> {
    let base = base.split('#').next().unwrap_or(base);
    let (scheme, rest) = base.split_once("://")?;
    if !has_scheme(&format!("{scheme}:"))
        || base.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return None;
    }
    let (rest, query) = match rest.split_once('?') {
        Some((r, q)) => (r, Some(q)),
        None => (rest, None),
    };
    let (authority, path) = rest.find('/').map_or((rest, ""), |i| rest.split_at(i));
    (!authority.is_empty()).then_some((scheme, authority, path, query))
}

pub fn validate_base_url(base: &str) -> Result<(), String> {
    split_base(base).map(|_| ()).ok_or_else(|| {
        format!(
            "Invalid baseUrl {base:?}: expected an absolute URL such as https://example.com/docs/"
        )
    })
}

fn remove_dot_segments(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let segments: Vec<&str> = path.split('/').collect();
    for (i, segment) in segments.iter().enumerate() {
        let last = i + 1 == segments.len();
        match *segment {
            "." | ".." => {
                if *segment == ".." && out.len() > 1 {
                    out.pop();
                }
                if last {
                    out.push("");
                }
            }
            s => out.push(s),
        }
    }
    // The leading empty segment of an absolute path is never popped, so it stays absolute.
    out.join("/")
}

/// Resolves `relative` against `base` as RFC 3986 section 5.2 describes.
pub fn resolve_against_base(base: &str, relative: &str) -> String {
    if has_scheme(relative) {
        return relative.to_string();
    }
    let Some((scheme, authority, base_path, base_query)) = split_base(base) else {
        return relative.to_string();
    };
    if relative.starts_with("//") {
        return format!("{scheme}:{relative}");
    }

    let (rest, fragment) = match relative.split_once('#') {
        Some((r, f)) => (r, Some(f)),
        None => (relative, None),
    };
    let (rel_path, rel_query) = match rest.split_once('?') {
        Some((p, q)) => (p, Some(q)),
        None => (rest, None),
    };

    let (path, query) = if rel_path.is_empty() {
        (base_path.to_string(), rel_query.or(base_query))
    } else if rel_path.starts_with('/') {
        (remove_dot_segments(rel_path), rel_query)
    } else {
        let dir = base_path.rfind('/').map_or("/", |i| &base_path[..=i]);
        (remove_dot_segments(&format!("{dir}{rel_path}")), rel_query)
    };

    let mut url = format!("{scheme}://{authority}{path}");
    if let Some(q) = query {
        url.push('?');
        url.push_str(q);
    }
    if let Some(f) = fragment {
        url.push('#');
        url.push_str(f);
    }
    url
}

fn has_scheme(url: &str) -> bool {
    let Some((scheme, _)) = url.split_once(':') else {
        return false;
    };

    let mut chars = scheme.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_against_base() {
        assert_eq!(
            resolve_against_base("https://example.com", "https://other.com/page"),
            "https://other.com/page"
        );

        assert_eq!(
            resolve_against_base("https://example.com/dir/page", "/other"),
            "https://example.com/other"
        );

        assert_eq!(
            resolve_against_base("https://example.com/dir/page", "other"),
            "https://example.com/dir/other"
        );

        assert_eq!(
            resolve_against_base("https://example.com/page", "#section"),
            "https://example.com/page#section"
        );
    }

    #[test]
    fn test_has_unsafe_scheme_detects_dangerous_schemes() {
        assert!(has_unsafe_scheme("javascript:alert(1)"));
        assert!(has_unsafe_scheme("JaVaScRiPt:alert(1)"));
        assert!(has_unsafe_scheme("vbscript:msgbox(1)"));
        assert!(has_unsafe_scheme("data:text/html;base64,AAAA"));
        assert!(has_unsafe_scheme("file:///etc/passwd"));
        assert!(has_unsafe_scheme("blob:https://example.com/id"));
        assert!(has_unsafe_scheme("  javascript:alert(1)"));
        assert!(has_unsafe_scheme("\u{1}javascript:alert(1)"));
        assert!(has_unsafe_scheme("java\tscript:alert(1)"));
        assert!(has_unsafe_scheme("java\nscript:alert(1)"));
    }

    #[test]
    fn test_has_unsafe_scheme_allows_normal_urls() {
        assert!(!has_unsafe_scheme("https://example.com"));
        assert!(!has_unsafe_scheme("http://example.com/javascript:"));
        assert!(!has_unsafe_scheme("mailto:a@b.c"));
        assert!(!has_unsafe_scheme("ftp://files.example"));
        assert!(!has_unsafe_scheme("/relative/javascript:alert"));
        assert!(!has_unsafe_scheme("#frag"));
        assert!(!has_unsafe_scheme("javascript"));
        assert!(!has_unsafe_scheme(""));
    }

    #[test]
    fn test_resolve_against_base_keeps_host_when_base_has_no_path() {
        assert_eq!(
            resolve_against_base("https://example.com", "a.png"),
            "https://example.com/a.png"
        );
        assert_eq!(
            resolve_against_base("https://example.com", "img/a b.png"),
            "https://example.com/img/a b.png"
        );
    }

    #[test]
    fn test_resolve_against_base_preserves_absolute_schemes() {
        for url in [
            "HTTP://other.example/image.png",
            "Ftp://files.example/image.png",
            "mailto:user@example.com",
            "custom+v1:value",
        ] {
            assert_eq!(resolve_against_base("https://example.com/page", url), url);
        }
    }
}
