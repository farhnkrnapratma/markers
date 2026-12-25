# Limitations

Known gaps in markers 0.1.0-alpha.1: constructs that convert differently from what you might expect, and content it does not convert at all.

## Prerequisites

- None to read this page. Each gap shows real output from markers 0.1.0-alpha.1.

## Emphasis around a single asterisk

An `*` inside emphasis is not escaped when it is the only one in its text, so the emphasis closes early:

| HTML | Markdown |
| --- | --- |
| `<em>a*b</em>` | `*a*b*` |

This renders as *a* followed by `b*`.

## Adjacent ordered lists

Two `<ol>` elements in a row are written as two lists separated by a blank line, which CommonMark reads as one list. `reversed` is ignored: items are always numbered upwards from `start`.

| HTML | Markdown |
| --- | --- |
| `<ol><li>a</li></ol><ol><li>b</li></ol>` | <pre>1. a<br><br>1. b</pre> |
| `<ol reversed start="3"><li>a</li><li>b</li></ol>` | <pre>3. a<br>4. b</pre> |

## Same URL, different titles

With `linkStyle: "referenced"`, links to the same URL share one reference and its first title, even when their titles differ:

| HTML | Markdown |
| --- | --- |
| `<a href="https://a.example" title="First">A</a> <a href="https://a.example" title="Second">B</a>` | <pre>&#91;A&#93;&#91;1&#93; &#91;B&#93;&#91;1&#93;<br><br>&#91;1&#93;: https://a.example "First"</pre> |

## Not converted

- Images in CSS, `srcset` candidates other than the `<img>` source, and `<video>` and `<audio>`.
- Math (MathML) and SVG text.
- Content rendered by JavaScript: markers reads the HTML it is given.

## See also

- [Troubleshooting](../02-guides/08-troubleshooting.md)

---

← [Text escaping](02-text-escaping.md) · [Index](../README.md)
