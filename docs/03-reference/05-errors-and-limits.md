# Errors and limits

What markers rejects, the exact messages, and its built-in limits.

## Prerequisites

- markers installed ([Installation](../01-getting-started/01-installation.md)). The examples run in Node.js or Bun.

## Errors

Conversion itself never fails: any input, however broken, gives Markdown. Only invalid options are rejected, before anything is converted. This prints the error for each invalid option:

```js
import { convert } from "@farhnkrnapratma/markers";

const attempts = [
  { excludeSelectors: ["p["] },
  { includeSelectors: ["a:hover"] },
  { baseUrl: "example.com" },
  { headingStyle: "big" },
  { codeFence: "x" },
  { bulletMarker: "x" },
  { linkStyle: "footnote" },
];
for (const options of attempts) {
  try {
    convert("<p>x</p>", options);
  } catch (error) {
    console.log(`${error.code}: ${error.message}`);
  }
}
```

Output:

```text
GenericFailure: invalid exclude selector "p[": Unexpected EOL
GenericFailure: unsupported include selector "a:hover": pseudo-classes and pseudo-elements that depend on a live page (such as :hover, :focus, :visited or ::before) cannot match static HTML; use tag, class, id, attribute and structural selectors
GenericFailure: Invalid baseUrl "example.com": expected an absolute URL such as https://example.com/docs/
GenericFailure: invalid headingStyle "big": expected "atx" or "setext"
GenericFailure: invalid codeFence "x": expected "`" or "~"
GenericFailure: invalid bulletMarker "x": expected "-", "*" or "+"
GenericFailure: invalid linkStyle "footnote": expected "inline" or "referenced"
```

| Cause | Message starts with |
| --- | --- |
| A selector that is not valid CSS | `invalid exclude selector` (or `include`) |
| A pseudo-class that needs a live page, such as `:hover` | `unsupported include selector` (or `exclude`) |
| A `baseUrl` that is not absolute | `Invalid baseUrl` |
| Any other option outside its values | `invalid headingStyle`, `invalid codeFence`, … |

In JavaScript, `convert` throws an `Error` whose `code` is `GenericFailure`, and `convertAsync` rejects with it:

```js
import { convertAsync } from "@farhnkrnapratma/markers";

await convertAsync("<p>x</p>", { headingStyle: "big" }).catch((error) => console.log(error.message));
```

Output:

```text
invalid headingStyle "big": expected "atx" or "setext"
```

In Rust, `convert_with_options` returns `Err(message)` for selectors and `base_url`; `code_fence` and `bullet_marker` are not checked there.

## Limits

| Limit | Value | Beyond it |
| --- | --- | --- |
| Nesting depth of the input | 5,000 elements | Tags are stripped and the text is converted as plain paragraphs, one per block |
| Depth walked for structure | 256 levels | Deeper elements become plain paragraphs, one per block, without other Markdown structure; inside table cells and links they stay on one line |
| Input size | None | Time and memory grow with the input; cap it yourself |

## See also

- [Handle untrusted HTML](../02-guides/07-handle-untrusted-html.md)

---

← [Rust API](04-rust-api.md) · [Index](../README.md) · [How conversion works](../04-explanation/01-how-conversion-works.md) →
