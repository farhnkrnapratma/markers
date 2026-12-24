# Untrusted HTML

markers is built to read pages you do not control.

## Unsafe links

Links and images whose URL starts with `javascript:`, `vbscript:`, `data:`, `file:` or `blob:` (in any case, after leading spaces and control characters) are removed. A link keeps its text; an image is dropped:

| Before | After |
| --- | --- |
| `<a href="javascript:alert(1)">click</a>` | `click` |
| `<img src="javascript:x" alt="j">` | (nothing) |

Every other URL is kept, including relative ones and `http:`.

## Raw HTML in the output

Most elements become Markdown. A few inline elements without a Markdown form are written as HTML with their text escaped: `<abbr title="…">`, `<mark>`, `<sub>`, `<sup>` and `<kbd>` ([HTML elements](../03-reference/03-elements.md)). Text that looks like a tag is escaped (`&lt;tag&gt;` becomes `\<tag>`), so the page cannot add other HTML to the output. If you render the Markdown to HTML for people to see, run that HTML through a sanitizer as you would for any Markdown.

## Hostile nesting

- A document nested more than 5,000 elements deep is not parsed as a tree. Its tags are stripped and the remaining text is converted, so the stack cannot be exhausted.
- Below that, elements more than 256 levels deep are not walked for structure; their text is still kept.

## Size and time

There is no size limit: conversion time and memory grow with the size of the page. Cap the input yourself, for example by checking `Content-Length` or the body length before converting, and use `convertAsync` in Node.js so a large page does not block the event loop.

## Fetching pages

markers does not fetch anything. When you fetch pages for it, do not fetch URLs taken from user input without checking them, or a request could reach internal hosts.
