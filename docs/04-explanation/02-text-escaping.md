# Text escaping

Why markers escapes so little, and why that is still safe.

## Prerequisites

- None to read this page. [HTML elements](../03-reference/03-html-elements.md) shows the escaped output for each element.

## The problem

Text from a web page can contain characters that mean something in Markdown. `# Sale` at the start of a paragraph would become a heading; `[click](javascript:…)` would become a link. A converter has to stop that. The simple fix, a backslash before every punctuation character, makes the text hard to read: `snake\_case`, `5 \* 3`, `C:\\path`. That costs tokens and confuses readers, human or model.

## Escape only what would change the Markdown

markers escapes a character only where it would change how the Markdown is read:

| Text | Output | Why |
| --- | --- | --- |
| `<p>snake_case, a*b, 5 * 3 and C:\path</p>` | `snake_case, a*b, 5 * 3 and C:\path` | Nothing here can form Markdown |
| `<p># not a heading</p>` | `\# not a heading` | `# ` at the start of a line would start a heading |
| `<p>1. not a list</p>` | `1\. not a list` | `1. ` at the start of a line would start a list |
| `<p>*not emphasis*</p>` | `\*not emphasis\*` | Two `*` that could pair up would make emphasis |
| `<p>[not a link](x)</p>` | `\[not a link\](x)` | `[` and `]` could start a link |

Always escaped: `[`, `]`, backticks, `~`, a `<` that would start a tag, a `\` before punctuation and an `&` that would start an entity. Escaped only at the start of a line: heading `#`, `>`, list markers and thematic breaks. `*` and `_` are escaped only when two of them could pair up.

## Proven, not only tested

The decisions about which bytes get a backslash, an entity or a percent-encoding live in a small kernel, `src/kernel/escape.rs`. It is written in a subset of Rust that [Aeneas](https://github.com/AeneasVerif/aeneas) translates to [Lean 4](https://lean-lang.org/), and `proofs/` holds machine-checked proofs about that translation. Among them:

- a CommonMark reader sees exactly the original text, so escaping never changes the words;
- every `[`, `]`, backtick, `~`, and every `<` that could open a tag reaches the reader escaped, so text can never open a link, a code span, a fence or raw HTML;
- link destinations, link titles, image alt text and HTML attribute values can never end early or break out.

Production code calls the kernel directly, so the code that was proven is the code that runs. See [`proofs/README.md`](https://github.com/farhnkrnapratma/markers/blob/main/proofs/README.md) for the full list.

## See also

- [HTML elements › Text](../03-reference/03-html-elements.md#text)
- [Handle untrusted HTML](../02-guides/07-handle-untrusted-html.md)

---

← [How conversion works](01-how-conversion-works.md) · [Index](../README.md) · [Limitations](03-limitations.md) →
