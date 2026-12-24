//! Regression tests for the 0.1.0-alpha.6 conversion fixes.

use crate::{ConversionOptions, convert, convert_with_options};

fn with(html: &str, options: ConversionOptions) -> Result<String, String> {
    convert_with_options(html, &options)
}

fn based(base: &str, html: &str) -> String {
    with(
        html,
        ConversionOptions::new().base_url(Some(base.to_string())),
    )
    .unwrap()
}

#[test]
fn nested_lists_indent_by_the_parent_marker_only() {
    let md =
        convert("<ul><li>a<ul><li>b<ul><li>c<ul><li>d</li></ul></li></ul></li></ul></li></ul>");
    let lines: Vec<&str> = md.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines, ["- a", "  - b", "    - c", "      - d"], "{md}");

    let md = convert("<ol><li>a<ol><li>b<ul><li>c</li></ul></li></ol></li></ol>");
    let lines: Vec<&str> = md.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(lines, ["1. a", "   1. b", "      - c"], "{md}");

    let items: String = (1..=10)
        .map(|i| format!("<li>i{i}<ul><li>s</li></ul></li>"))
        .collect();
    let md = convert(&format!("<ol>{items}</ol>"));
    assert!(md.contains("10. i10\n\n    - s"), "{md}");
}

#[test]
fn ordered_lists_keep_a_zero_start() {
    assert_eq!(
        convert(r#"<ol start="0"><li>a</li><li>b</li></ol>"#),
        "0. a\n1. b"
    );
    assert_eq!(convert(r#"<ol start="-2"><li>a</li></ol>"#), "1. a");
    assert_eq!(convert(r#"<ul start="5"><li>a</li></ul>"#), "- a");
}

#[test]
fn text_that_looks_like_markdown_stays_text() {
    for (html, md) in [
        ("<p># not a heading</p>", "\\# not a heading"),
        ("<p>1. not a list</p>", "1\\. not a list"),
        ("<p>2) not a list</p>", "2\\) not a list"),
        ("<p>- not a list</p>", "\\- not a list"),
        ("<p>+ not a list</p>", "\\+ not a list"),
        ("<p>&gt; not a quote</p>", "\\> not a quote"),
        ("<p>---</p>", "\\---"),
        ("<p>===</p>", "\\==="),
        ("<p>## Heading-like</p>", "\\## Heading-like"),
        ("<p>####### seven</p>", "####### seven"),
        (
            "<p>*stars* and _under_ and `ticks` and ~~tilde~~</p>",
            "\\*stars\\* and \\_under\\_ and \\`ticks\\` and \\~\\~tilde\\~\\~",
        ),
        (
            "<p>snake_case, a*b, 5 * 3, it's `one, C:\\Users, ~x</p>",
            "snake_case, a*b, 5 * 3, it's \\`one, C:\\Users, \\~x",
        ),
        ("<p>a \\* b</p>", "a \\\\* b"),
        (
            "<p>a ` b <code>&lt;img src=x onerror=alert(1)&gt;</code></p>",
            "a \\` b `<img src=x onerror=alert(1)>`",
        ),
        (
            "<p>#hashtag and #1 and - dash</p>",
            "#hashtag and #1 and - dash",
        ),
        ("<p>-5 degrees</p>", "-5 degrees"),
        ("<p>= sign</p>", "= sign"),
        ("<p>=</p>", "\\="),
        ("<p>* * *</p>", "\\* * *"),
        (
            "<p>&amp;copy; and &amp;#42; and a &amp; b</p>",
            "\\&copy; and \\&#42; and a & b",
        ),
        ("<p>2024. was a year</p>", "2024\\. was a year"),
        (
            "<p>1234567890. is too long for a list</p>",
            "1234567890. is too long for a list",
        ),
        ("<p>a<br>1. b</p>", "a\\\n1\\. b"),
    ] {
        assert_eq!(convert(html), md, "{html}");
    }
}

#[test]
fn inline_elements_keep_the_spaces_around_them() {
    assert_eq!(convert("<p>a<em> b </em>c</p>"), "a *b* c");
    assert_eq!(convert("<p>a<strong> b</strong>c</p>"), "a **b**c");
    assert_eq!(convert("<p>a<del>b </del>c</p>"), "a~~b~~ c");
    assert_eq!(convert("<p>a<a href=\"/x\"> b </a>c</p>"), "a [b](/x) c");
    assert_eq!(convert("<p>x<strong> </strong>y</p>"), "x y");
    assert_eq!(
        convert("<p>c <strong> </strong>d and a <em> b </em> c</p>"),
        "c d and a *b* c"
    );
}

#[test]
fn generic_blocks_are_separate_paragraphs() {
    assert_eq!(convert("<div>one</div><div>two</div>"), "one\n\ntwo");
    assert_eq!(
        convert("<section>a</section><article>b</article>"),
        "a\n\nb"
    );
    assert_eq!(convert("<div></div><div>x</div>"), "x");
}

#[test]
fn figures_without_images_keep_their_content() {
    assert_eq!(
        convert("<figure><blockquote>q</blockquote><figcaption>c</figcaption></figure>"),
        "> q\n\nc"
    );
}

#[test]
fn autolinks_only_for_absolute_uris_and_emails() {
    assert_eq!(convert(r#"<a href="/docs">/docs</a>"#), "[/docs](/docs)");
    assert_eq!(convert(r##"<a href="#top">#top</a>"##), "[#top](#top)");
    assert_eq!(
        convert(r#"<a href="https://e.com">https://e.com</a>"#),
        "<https://e.com>"
    );
    assert_eq!(convert(r#"<a href="mailto:a@b.c">a@b.c</a>"#), "<a@b.c>");
    assert_eq!(
        convert(r#"<a href="mailto:a@b">x@</a>"#),
        "[x@](mailto:a@b)"
    );
    assert_eq!(
        convert(r#"<a href="mailto:nope">nope</a>"#),
        "[nope](mailto:nope)"
    );
}

#[test]
fn include_selectors_reach_inside_dropped_elements() {
    let options = |inc: &str| ConversionOptions::new().include_selectors(vec![inc.to_string()]);
    assert_eq!(
        with(
            r#"<nav><a href="/x">keep</a> drop</nav><p>body</p>"#,
            options("nav a")
        )
        .unwrap(),
        "[keep](/x)\n\nbody"
    );
    let ad = |inc: &str| options(inc).exclude_selectors(vec![".ad".to_string()]);
    assert_eq!(
        with(
            r#"<div class="ad"><p>x</p><section><p class="keep">y</p></section></div>"#,
            ad(".keep")
        )
        .unwrap(),
        "y"
    );
    assert_eq!(
        with(r#"<div class="ad"><p>x</p></div><p>z</p>"#, ad(".keep")).unwrap(),
        "z"
    );
}

#[test]
fn base_url_follows_rfc_3986() {
    let base = "https://example.com/blog/post/";
    for (href, url) in [
        ("../a", "https://example.com/blog/a"),
        ("./a", "https://example.com/blog/post/a"),
        ("../../../../a", "https://example.com/a"),
        ("#f", "https://example.com/blog/post/#f"),
        ("?q=1", "https://example.com/blog/post/?q=1"),
        ("/a/./b/../c", "https://example.com/a/c"),
        ("//cdn.example/x", "https://cdn.example/x"),
        ("https://other.example/y", "https://other.example/y"),
    ] {
        assert_eq!(
            based(base, &format!(r#"<a href="{href}">l</a>"#)),
            format!("[l]({url})"),
            "{href}"
        );
    }
    assert_eq!(
        based("https://example.com/a?x=1#h", r#"<a href="?y">l</a>"#),
        "[l](https://example.com/a?y)"
    );
    assert_eq!(
        based("https://example.com", r#"<img src="i.png" alt="i">"#),
        "![i](https://example.com/i.png)"
    );
    assert_eq!(
        based("https://example.com/a/b", r#"<a href="..">l</a>"#),
        "[l](https://example.com/)"
    );
}

#[test]
fn invalid_base_url_is_an_error() {
    for base in [
        "not a url",
        "example.com/docs",
        "https://",
        "/docs/",
        "1http://x",
    ] {
        let err = with(
            "<p>x</p>",
            ConversionOptions::new().base_url(Some(base.to_string())),
        )
        .unwrap_err();
        assert!(err.contains("Invalid baseUrl"), "{base}: {err}");
    }
}

#[test]
fn live_page_pseudo_classes_get_a_clear_error() {
    let err = with(
        "<p>x</p>",
        ConversionOptions::new().exclude_selectors(vec!["a:hover".to_string()]),
    )
    .unwrap_err();
    assert!(
        err.contains("cannot match static HTML") && !err.contains("report this"),
        "{err}"
    );
    let err = with(
        "<p>x</p>",
        ConversionOptions::new().exclude_selectors(vec!["[".to_string()]),
    )
    .unwrap_err();
    assert!(err.starts_with("invalid exclude selector"), "{err}");
}

#[test]
fn split_backticks_and_tildes_cannot_open_a_code_fence() {
    // Unescaped, the paragraph would read `~~~` and open a fence that the <pre> fence closes,
    // turning the code's escaped HTML into raw HTML.
    let options = ConversionOptions::new().code_fence('~');
    let html = "<p>~<span>~</span>~</p><pre><code>&lt;img src=x onerror=alert(1)&gt;</code></pre>";
    let md = with(html, options).unwrap();
    assert!(md.starts_with("\\~\\~\\~\n"), "{md}");
    let md = convert("<p>`<span>`</span>`</p>");
    assert_eq!(md, "\\`\\`\\`");
}

#[test]
fn a_trailing_backslash_cannot_break_out_of_a_link() {
    let md = convert(r#"<a href="x" title="<img src=x>">a\ </a>"#);
    assert_eq!(md, r#"[a\\](x "\<img src=x>")"#);
    assert_eq!(convert(r"<p>a\ b and C:\path</p>"), r"a\\ b and C:\path");
}
