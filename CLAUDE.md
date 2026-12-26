# Tonight We Play: working rules

Tonight We Play is a game shelf for a household: a Rust core compiled to wasm,
under one shell, the PWA in `apps/web`. This file is the only place guidance
lives. `../plumbline` is the project these conventions come from.

## Rules for writing code

- **Source carries no comments.** There are no line, block or doc comments in
  any language, in any tracked file. Names, types and tests carry the meaning;
  anything a reader must know that the code cannot say goes here. CI enforces
  it (`apps/web/scripts/no-comments.mjs`; `--fix` strips). Tool directives
  (`svelte-ignore`, `@ts-`, `eslint-`, `/// <reference>`, shebangs) are
  allowed.
- **Add no new Markdown files.** The same check holds the list of the ones
  that exist. Do not write planning, decision or analysis documents.
- **No source file runs past 3,000 lines**, and the shell uses no `any` type.
  The same check counts both.
- **A rule belongs to the core.** What fits tonight, how a game is ranked, how
  a field is cleaned, how two shelves merge and every figure shown are worked
  out in `crates/core` and crossed over the ABI. The shell words the answer,
  draws it, and owns only what the core cannot know: the clock, the window,
  input, storage.
- **The core is pure.** It has no clock, no randomness and no storage. The
  shell supplies every timestamp (`now`, milliseconds) and every id
  (`crypto.randomUUID()`).
- **Use a table instead of a branch.** A style, an occasion, a liking, a sort,
  a theme or a language is a row in a table (`core::vocab`, `core::theme`,
  `core::i18n`) that code reads, never an `if` on its name.
- **Every user-visible string is in the catalogue**,
  `crates/core/src/i18n/en.json`. `en` is the source and a missing key falls
  back to it. `apps/web/scripts/check-i18n.mjs` fails on a key the shell asks
  for that the catalogue lacks, and on a key nothing uses. It does not yet
  catch a literal typed into markup, so do not type one. A token's label is
  the key `<group>.<token>`, and a core test holds every token to having one.
- **Shipped copy is plain, standard app copy.** Use short imperative labels
  and flat sentences, number first.
- **The shelf document is frozen** (below) and evolves additively only. Every
  record carries unknown keys back out on save, so an older build never strips
  a newer build's field.
- **A delete records a tombstone**, or a merge brings the thing back.

## Product rules

- There is one shell, the PWA. There is no account, no server and no first-run
  screen: the shelf is the first screen.
- A shelf belongs to a household, so the copy says "we".
- A backup is the whole shelf document as one file. Restore merges by default
  and replaces only after a second confirmation.
- Restore merges (`core::merge`) by id with the newer edit winning; a
  tombstone at or after a record's last edit removes it. Merging the same file
  twice changes nothing.
- Facts about a device stay on the device and are never in a backup: the
  theme, the language and the date of the last backup live in `localStorage`.
- Sync is not built. It will sit on the merge, which is why records carry
  `edited` stamps and deletes leave tombstones.
- The shelf is the only list. Sorted by fit, its default, it ranks with the
  Tonight score and says why; there is no separate Tonight screen.
- Tonight (`core::tonight`) offers games that are on the shelf, fit the player
  count, can be finished in the time given and are not disliked. The score is
  the liking, plus bonuses for the occasion, for being best at this count, for
  not having been played in 60 days and for never having been played.
- A player count in `badPlayers` is one we have ruled out: the game is never
  offered at that count and never fills a place at it.
- A zero in a number field means "not known", and a game with an unknown
  player count or time fits any.
- Every text role clears WCAG AA on every surface in every theme, and a core
  test holds the table to it. `System` resolves to Nord Light and Nord.

## Layout of the tree

| Path | What it is |
|------|------------|
| `crates/core` | Pure domain: the shelf, cleaning, views, tonight, merge, the catalogue and theme tables |
| `crates/ffi` | The flat C ABI, compiled to `wasm32-unknown-unknown` for the shell, and the wire type generator |
| `crates/kit-catalogue` | A reusable string catalogue. It knows nothing about this app |
| `crates/kit-palette` | A reusable theme table with contrast checks. It knows nothing about this app |
| `apps/web` | The PWA: Svelte 5 over the core |
| `apps/web/src/kit` | Shell modules that know nothing about this app: strings, theme painting, IndexedDB |

The two kit crates and `apps/web/src/kit` must never import from the app, so
that they can move to a repository of their own.

## The ABI

- There is one opaque handle, the engine, which holds the shelf in memory.
  `tonight_open` takes the stored document's bytes and returns null when they
  cannot be read; empty bytes open an empty shelf.
- `tonight_call` takes one JSON request, tagged by `op`, and returns
  NUL-terminated UTF-8 JSON, camelCase: `{"ok": answer}` or
  `{"error": {"code", "field"}}`. The caller frees it with
  `tonight_string_free`. Inputs are lent with `tonight_alloc` and
  `tonight_free`.
- The wasm module imports nothing.
- **The shell's types are generated** from the Rust wire structs into
  `apps/web/src/engine/wire.generated.ts`:
  `cargo run -p tonight-ffi --features ts --bin tonight-tsgen`. CI fails on
  drift. An answer is a named struct, never `serde_json::json!`.
- A new op needs a row in `Answers` (`apps/web/src/engine/engine.ts`), which
  maps each op to its answer type.
- On a serde enum, `rename_all` renames variants only; a tagged union also
  needs `rename_all_fields = "camelCase"`.

## The web shell

- The engine runs on the main thread. Calls are synchronous and small.
- **Reads go through `session.read()`**, which depends on `session.rev`.
  **Writes go through `session.write()`**, which calls the engine, stores the
  whole exported document in IndexedDB (`tonightweplay` › `home` › `shelf`)
  and bumps `rev`. Another tab is told over a `BroadcastChannel` and reopens
  the engine from storage.
- A stored document that cannot be read is never written over until the
  reader chooses to start an empty shelf, and they are offered the raw bytes
  first.
- Routes are in the hash (`lib/route.svelte.ts`), so GitHub Pages needs no
  rewrite rule, and the build uses relative paths.
- The engine is `apps/web/src/engine/tonight_ffi.wasm`, copied in by
  `npm run pack:wasm` and never tracked. Vite hashes it with the bundle, so
  the script and the engine cannot drift apart.
- The service worker stores the files named by the build's
  `shell-manifest.json` on install. Hashed assets are cache-first; everything
  else is network-first with a short timeout.
- The whole English catalogue is bundled into the shell as the seed, because
  a failed boot must still be able to say so.
- The theme is painted before the app mounts from the copy cached in
  `localStorage`. The defaults in `app.css` are the two system themes.
- A form must not move under the finger. `TagInput` reserves its row for that
  reason: adding a tag on blur once shifted the form and the next tap missed.

## The shelf document (frozen)

`tonightweplay-shelf-v1` is one JSON object:
`{format, games: [...], plays: [...], tombstones: [{id, deleted}]}`.

- A game is `{id, name, status, minPlayers, maxPlayers, bestPlayers,
  badPlayers, minMinutes, maxMinutes, weight, style, cooperative, subcategories,
  liking, occasions, playsBefore, notes, forSale, added, edited, image}`.
  `image` is optional: a `data:image/` URI of the box, small enough to ride in
  the document. Only an embedded image is ever drawn, so a shelf file cannot
  make the app fetch anything.
- A play is `{id, gameId, at}`: the moment it was logged and nothing else.
  It is never edited, only logged and removed.
- Stamps are milliseconds since the epoch.
- Tokens are stored as strings, so a document with a token this build does
  not know still opens.
- A document in another format is refused, never guessed at.

## Testing

- A regression test must be able to fail against the bug it describes.
- A run tests only what was rebuilt. After touching a Rust crate, rebuild the
  wasm and run `npm run pack:wasm` before the browser tests.
- The browser tests run against `vite preview`, so run `npm run build` first.

## Verification

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
cargo build --locked -p tonight-ffi --release --target wasm32-unknown-unknown
cd apps/web && npm run pack:wasm && npm run check && npm run build && npm run test:e2e
```

## Releases

Every push to `main` runs `.github/workflows/pages.yml`: it runs CI, builds
the site and deploys it to GitHub Pages. The repository's Pages source must be
set to GitHub Actions.
