# Choose selectors

Pick the CSS selectors for `excludeSelectors` and `includeSelectors`. Use this when the output contains parts of the page you do not want, or misses parts you do.

## Prerequisites

- A conversion that already works ([Convert your first page](../01-getting-started/02-convert-your-first-page.md)).

## Exclude what you do not want

An element that matches an exclude selector is dropped with everything inside it. Selectors are the ones `querySelectorAll` accepts: type, class, id, attribute, descendant and child combinators, and structural pseudo-classes.

```js
import { convert } from "@farhnkrnapratma/markers";

const html = '<main><h1>Title</h1><div class="ads">Buy</div></main><footer>(c) 2026</footer>';
console.log(convert(html, { excludeSelectors: ["footer", ".ads"] }));
```

Output:

```md
# Title
```

Structural pseudo-classes such as `:first-child`, `:nth-child()`, `:not()`, `:is()` and `:has()` work:

```js
import { convert } from "@farhnkrnapratma/markers";

const html = "<ul><li>First</li><li>Second</li><li>Third</li></ul>";
console.log(convert(html, { excludeSelectors: ["li:first-child", "li:nth-child(3)"] }));
```

Output:

```md
- Second
```

## Keep something that is dropped by default

An include selector overrides a drop of the element it matches, including the built-in drops such as `<nav>`:

```js
import { convert } from "@farhnkrnapratma/markers";

const html = '<nav><ul><li><a href="/a">A</a></li></ul></nav><p>Main text</p>';
console.log(convert(html));
console.log("---");
console.log(convert(html, { includeSelectors: ["nav"] }));
```

Output:

```md
Main text
---
- [A](/a)

Main text
```

## Keep one part of an excluded region

An include selector also reaches inside an excluded element. The matching part is kept as its own block, and the rest of the region stays dropped:

```js
import { convert } from "@farhnkrnapratma/markers";

const html = '<footer><p>(c) 2026</p><p class="keep">Contact us</p></footer><p>Main text</p>';
console.log(convert(html, { excludeSelectors: ["footer"], includeSelectors: [".keep"] }));
```

Output:

```md
Contact us

Main text
```

## Troubleshooting

Selectors are checked before anything is converted. An invalid selector, or a pseudo-class that needs a live page (`:hover`, `:focus`, `:visited`), throws an error naming it:

```js
import { convert } from "@farhnkrnapratma/markers";

for (const selector of ["p[", "a:hover"]) {
  try {
    convert("<p>x</p>", { excludeSelectors: [selector] });
  } catch (error) {
    console.log(error.message);
  }
}
```

Output:

```text
invalid exclude selector "p[": Unexpected EOL
unsupported exclude selector "a:hover": pseudo-classes and pseudo-elements that depend on a live page (such as :hover, :focus, :visited or ::before) cannot match static HTML; use tag, class, id, attribute and structural selectors
```

## See also

- [Options › excludeSelectors](../03-reference/02-options.md#excludeselectors) and [includeSelectors](../03-reference/02-options.md#includeselectors)
- [HTML elements › Dropped](../03-reference/03-html-elements.md#dropped): what is dropped without a selector.

---

← [Convert a web page for an LLM](01-convert-a-web-page-for-an-llm.md) · [Index](../README.md) · [Use markers in a browser](03-use-markers-in-a-browser.md) →
