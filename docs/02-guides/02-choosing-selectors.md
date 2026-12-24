# Choosing selectors

`excludeSelectors` and `includeSelectors` take CSS selectors, as `querySelectorAll` does: type, class, id, attribute, descendant and child combinators, and structural pseudo-classes.

## Excluding

An element that matches an exclude selector is dropped with everything inside it:

```ts
convert(page, { excludeSelectors: ["footer", "aside", ".ads", "[aria-hidden=true]"] });
```

| Before | After |
| --- | --- |
| `<main><h1>Title</h1><div class="ads">Buy</div></main><footer>(c)</footer>` | `# Title` |

## Including

An include selector overrides the exclusion of the element it matches, including the built-in drops such as `<nav>`:

```ts
convert('<nav><ul><li><a href="/a">A</a></li></ul></nav><p>m</p>', { includeSelectors: ["nav"] });
// "- [A](/a)\n\nm"
```

It works on the element itself, not on things inside an excluded element. When an element is dropped, so is everything inside it, even a part that matches an include selector:

```ts
convert('<footer><p class="keep">K</p></footer><p>main</p>', {
  excludeSelectors: ["footer"],
  includeSelectors: [".keep"],
});
// "main": the footer is dropped, .keep with it
```

To keep part of a region, exclude the parts you do not want rather than the whole region, for example `footer > :not(.keep)`.

## Tips

- Prefer stable hooks: landmark elements (`header`, `footer`, `aside`), roles (`[role=banner]`) and ids, rather than generated class names.
- Selectors are checked before conversion. An invalid one throws, naming it: `invalid exclude selector "p[": Unexpected EOL` ([Errors and limits](../03-reference/05-errors-and-limits.md)).
- Structural pseudo-classes work (`:first-child`, `:nth-child()`, `:not()`, `:is()`, `:has()`). Pseudo-classes that depend on a browser, such as `:hover`, `:focus` or `:visited`, are rejected as invalid selectors.
