# @voicy/models

The speech model catalog Voicy offers, and the method that picks a
recommended, a faster and a more accurate model for someone's languages and
computer.

- `catalog.json`: every model with its files, sizes, checksums, languages and
  measured error rates. `bun run sync:catalog` copies it into the Rust app.
- `lib/`: compiled JavaScript and types. It is edited directly; there is no
  separate source.

Based on an MIT-licensed package; see LICENSE.
