# Limitations

These are the known gaps in 0.1.0-alpha.5.

## Text is not escaped

Only `[`, `]`, `\` and a `<` that would start a tag are escaped in text. A paragraph whose text is `# heading-like`, `1. list-like`, `> quote`, `---` or `*word*` comes out as that Markdown, and reads as a heading, a list, a quote, a rule or emphasis when the Markdown is rendered again. For LLM input this rarely matters; if you render the output, expect such paragraphs to change form.

## Lists nested three levels deep

Nested lists are indented more than CommonMark expects. Two levels render correctly, but a third level is indented four or more spaces past its parent's content and renders as a code block:

```md
- a

    - b

          - c
```

## Block elements without a Markdown form run together

`<div>`, `<section>` and other generic blocks add no line breaks of their own, so `<div>one</div><div>two</div>` gives `onetwo`. Pages that use `<p>`, headings and lists are not affected.

## Relative URLs

`baseUrl` is joined by simple rules rather than the full URL standard:

- `.` and `..` segments are kept: `../a` against `https://example.com/blog/post/` gives `https://example.com/blog/post/../a`. Browsers and HTTP clients resolve these when the link is followed, but the text is longer and two spellings of one URL do not match.
- A `#fragment` or `?query` drops the base's trailing slash: `#f` gives `https://example.com/blog/post#f`, which may be a different page from `…/post/#f`.
- A protocol-relative `//host/path` is kept as written.
- A `baseUrl` that is not a URL is not rejected; it is joined as text.

## Include selectors inside dropped elements

An include selector keeps the element it matches, but not when that element is inside a dropped one ([Choosing selectors](../02-guides/02-choosing-selectors.md#including)).

## Same URL, different titles

With `linkStyle: "referenced"`, links to the same URL share one reference and its first title, even when their titles differ.

## Not converted

- Images in CSS, `srcset` candidates other than the `<img>` source, and `<video>`/`<audio>`.
- Math (MathML) and SVG text.
- Content rendered by JavaScript: markers reads the HTML it is given.
