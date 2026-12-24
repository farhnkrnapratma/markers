# Limitations

These are the known gaps in 0.1.0-alpha.6.

## Emphasis around an asterisk

An `*` inside emphasis is not escaped when it is the only one in its text, so `<em>a*b</em>` gives `*a*b*`, which renders as *a* followed by `b*`.

## Adjacent ordered lists

Two `<ol>` elements in a row are written as two lists separated by a blank line, which CommonMark reads as one list. `reversed` on `<ol>` is ignored: items are always numbered upwards from `start`.

## Same URL, different titles

With `linkStyle: "referenced"`, links to the same URL share one reference and its first title, even when their titles differ.

## Not converted

- Images in CSS, `srcset` candidates other than the `<img>` source, and `<video>`/`<audio>`.
- Math (MathML) and SVG text.
- Content rendered by JavaScript: markers reads the HTML it is given.
