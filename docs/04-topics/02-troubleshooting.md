# Troubleshooting

## Navigation or footers are in the output

Only `<nav>` is dropped by default. Add the page's chrome to `excludeSelectors`, for example `["header", "footer", "aside", "[role=banner]"]` ([Choosing selectors](../02-guides/02-choosing-selectors.md)).

## Content is missing

- It is inside a built-in drop (`<nav>`, `<noscript>`, `<template>`, …) or matches an exclude selector. Add an include selector for it, or narrow the exclude selector.
- The page builds its content with JavaScript. Convert the HTML after it has rendered, for example from a headless browser.

## Relative links stay relative

Pass `baseUrl`, an absolute URL set to the page's final URL after redirects ([Converting pages](../02-guides/01-converting-pages.md#relative-urls)).

## `Cannot read properties of undefined (reading '__wbindgen_free')`

`convert` from `/lazy` was called before the module loaded. `await load()` first, or use `convertAsync` ([Browsers and Workers](../02-guides/03-browsers-and-workers.md#loading-on-demand)).

## `invalid … selector` or `unsupported … selector`

The selector is not valid CSS. A pseudo-class that needs a live page, such as `:hover`, gives `unsupported … selector` instead ([Errors and limits](../03-reference/05-errors-and-limits.md)).
