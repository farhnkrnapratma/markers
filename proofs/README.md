# Formal proofs

Machine-checked proofs, in [Lean 4](https://lean-lang.org/), about the security-critical kernels in
[`src/kernel`](../src/kernel). [Charon](https://github.com/AeneasVerif/charon) and
[Aeneas](https://github.com/AeneasVerif/aeneas) translate the Rust code into Lean, and the proofs are
about that translation. Production code calls the kernels directly, so the code that was proven is
the code that runs.

## What is proven

markers writes Markdown that other programs, often LLMs, read back. The kernels in
`src/kernel/escape.rs` decide which bytes get a backslash, an entity or a percent-encoding, so text
taken from HTML cannot turn into Markdown or HTML structure. Every rule there looks only at ASCII
bytes, which never occur inside a multi-byte UTF-8 sequence, so the byte-level kernels give the same
result as the character-level code they replaced, and valid UTF-8 stays valid.

### How a reader sees backslashes (`Markers/Reader.lean`)

`read` models how a CommonMark reader treats backslashes: a backslash before ASCII punctuation makes
that byte literal, and any other backslash is itself literal. **`read_encAux`** proves that when
every escaped byte is punctuation and every unescaped backslash is followed by a byte that is not,
the reader sees exactly the original bytes, each flagged with whether it was escaped.

### Link titles and image alt text (`link_title`, `image_alt`)

- **`link_title_read`**: a reader sees exactly the original title, with every `"`, `\` and `<`
  escaped, so none of them can end the title or start markup.
- **`image_alt_read`**: the same for alt text, with every `[`, `]` and `\` escaped, so none of
  them can end the alt text or start a link.

### HTML attribute values (`html_attribute`)

- **`html_attribute_safe`**: the output is the input with `&`, `"`, `<` and `>` replaced by
  `&amp;`, `&quot;`, `&lt;` and `&gt;`, and it holds no `"`, `<` or `>`, so an `<abbr title>`
  can never end its attribute or open a tag.

### Link destinations (`link_destination`)

- **`link_destination_safe`**: the output is the input with each space, control character, DEL,
  `(`, `)`, `<`, `>` and `\` written as `%XX` in upper-case hex, and it holds none of those bytes,
  so a destination can never end early or break out of `(...)`.

### Code delimiters (`delimiter_len`)

- **`delimiter_len_spec`**: the delimiter is at least the minimum (1 for a code span, 3 for a
  fence) and longer than every run of its byte in the code, so nothing in the code can close it:
  not a code span's backticks, and not a fence's backticks or tildes.

### Inline text (`inline_text`)

`escape_inline_text` passes a mask with the rules that need more than ASCII (emphasis flanking,
entities, a backslash before Unicode whitespace). The kernel honours the mask only on punctuation
and always applies its own fixed rules.

- **`inline_text_read`**: whatever the mask says, a reader sees exactly the original text, each
  byte flagged escaped exactly where the rules say so. The mask can only add escapes.
- **`inline_text_safe`**: every `[`, `]`, backtick and `~`, and every `<` before an ASCII letter,
  `/`, `!`, `?` or the end, reaches the reader escaped, so none of them can open a link, a code
  span, a fence or raw HTML, whatever the mask.

Each kernel function also has its own spec lemma, with termination and no integer overflow. The
size theorems assume the input is a few times smaller than `usize::MAX` (for example
`2 * text.len() <= usize::MAX`), which every input that fits in memory is.

The proofs use no `sorry` or `admit`. They depend only on Lean's standard axioms (`propext`,
`Classical.choice`, `Quot.sound`); CI checks this with `Axioms.lean` against `axioms.expected`.

## What is not proven

- **The reader model.** `read` states how CommonMark and GFM define backslash escapes. That real
  Markdown parsers follow it is an assumption, as is the rest of how they parse links, code spans,
  fences and HTML.
- **Line starts.** `escape_line_start` (`#`, `>`, `-`, `+`, `*`, ordered-list numbers, thematic
  breaks and setext underlines) uses Unicode whitespace and is covered only by tests.
- **The mask.** Emphasis flanking for `*` and `_`, entity detection for `&` and Unicode whitespace
  after `\` are covered only by tests. They can only add escapes, so they cannot weaken the
  theorems above.
- **Everything around the kernels.** HTML parsing, the pipeline, whitespace collapsing,
  `escape_newlines_in_link_text`, the order in which nodes are joined, and the padding of code spans
  that start or end with a backtick.
- **The tools.** Charon, Aeneas, the Lean kernel and the Aeneas Lean library are trusted. A bug in
  the translation would make the Lean model differ from the Rust code.

## Versions

| Tool | Version |
| --- | --- |
| Lean | `leanprover/lean4:v4.36.0` (`lean-toolchain`) |
| Aeneas and its Lean library | commit `e70d34ee2348bcac07f69e6ae5b0c874781d2965` (tag `nightly-2026.12.24-e70d34e`) |
| Charon | commit `bea3fcc27f625ee05ffe2a1acd1d761e8d2f32b9` (the `charon-pin` of that Aeneas commit) |
| Mathlib | `v4.36.0`, through the Aeneas library (`lake-manifest.json`) |

## Checking the proofs

Install [elan](https://github.com/leanprover/elan), then:

```sh
cd proofs
lake exe cache get   # prebuilt Mathlib, about 7 GB; do not build it locally
lake build
lake env lean Axioms.lean | diff - axioms.expected
```

`run proofs` runs the same commands.

## Regenerating the translation

`Markers/Types.lean` and `Markers/Funs.lean` are generated: never edit them by hand. After a change to
`src/kernel`, rebuild them and fix the proofs:

```sh
nix build -o charon 'github:aeneasverif/aeneas/e70d34ee2348bcac07f69e6ae5b0c874781d2965#charon'
nix build -o aeneas 'github:aeneasverif/aeneas/e70d34ee2348bcac07f69e6ae5b0c874781d2965#aeneas'
PATH="$PWD/charon/bin:$PWD/aeneas/bin:$PATH" bun scripts/extract-proofs.ts
```

The Nix builds take about 40 minutes the first time, because there is no binary cache. Kernel
code has to stay inside the subset Aeneas translates: byte slices and `Vec`, `while` loops without
an early `return`, `break` or `continue`, and no closures, iterators, trait generics or `unsafe`.

## CI

Both jobs end early unless `src/kernel`, `proofs/` or `scripts/extract-proofs.ts` changed, so other
pushes do not pay for them.

- `proofs` downloads the prebuilt Mathlib, builds the proofs and compares the axioms. The Lean
  toolchain, the compressed Mathlib files and the built Aeneas library are kept in the CircleCI
  cache, so only the first run after a version change compiles Aeneas.
- `proofs-extract` regenerates the translation with the pinned tools and fails if it differs from
  the committed files. It builds Charon and Aeneas on every run (about 20 minutes): their Nix
  closure is about 12 GB, too large to cache.
