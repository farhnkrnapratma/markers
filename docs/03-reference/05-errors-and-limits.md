# Errors and limits

## Errors

Conversion itself never fails: any input, however broken, gives Markdown. Only invalid options are rejected, before anything is converted.

| Cause | Message |
| --- | --- |
| A selector that is not valid CSS | `invalid exclude selector "p[": Unexpected EOL` (or `include`) |
| A browser-only pseudo-class, such as `:hover` | `invalid exclude selector "a:hover": …UnsupportedPseudoClassOrElement` |
| `headingStyle` other than `atx`/`setext` | `invalid headingStyle "big": expected "atx" or "setext"` |
| `codeFence` other than `` ` ``/`~` | `invalid codeFence "x": expected "`" or "~"` |
| `bulletMarker` other than `-`/`*`/`+` | `invalid bulletMarker …` |

In JavaScript, `convert` throws an `Error` (the native addon sets `code: "GenericFailure"`) and `convertAsync` rejects with it. In Rust, `convert_with_options` returns `Err(message)` for selectors; the style characters are not checked there.

## Limits

| Limit | Value | Beyond it |
| --- | --- | --- |
| Nesting depth of the input | 5,000 elements | The tags are stripped and the text is converted as one block |
| Depth walked for structure | 256 levels | Deeper elements contribute their text without Markdown structure |
| Input size | None | Time and memory grow with the input; cap it yourself |
