# Tonight We Play: working rules

Tonight We Play is a game shelf for a household: a Rust core compiled to wasm,
under one shell, the PWA in `apps/web`, with an optional Cloudflare Worker in
`worker` that keeps a shared shelf. This file is the only place guidance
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
  shell supplies every timestamp (`now`, milliseconds), every id
  (`crypto.randomUUID()`) and every seed (`seed`, 32 bits).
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

- There is one shell, the PWA. There is no account and no first-run screen:
  the shelf is the first screen. The app works in full with no server.
- **No shelf is ever tracked or published with the site.** A household's shelf
  lives on its devices, in its backups and, when shared, in the worker's store.
- A game has no notes. The `notes` key is retired and dropped on open.
- A shelf belongs to a household, so the copy says "we".
- A backup is the whole shelf document as one file. Restore merges by default
  and replaces only after a second confirmation.
- Restore merges (`core::merge`) by id with the newer edit winning; a
  tombstone at or after a record's last edit removes it. Merging the same file
  twice changes nothing.
- Facts about a device stay on the device and are never in a backup: the
  theme, the language, the date of the last backup and the code of the shared
  shelf live in `localStorage`.
- The shelf lists every game but the ones we wish for. Those are on the
  Wishlist, the same list asked for one status, and "Bought it"
  (`buyGame`) moves a game to the shelf and stamps it as added then. A
  wished game is never offered tonight and fills no place in Coverage.
- A link shared to the app, or given to "Add link" on the Wishlist, adds a
  wished game at once (`wish`) and keeps the link on it. "Add link" takes
  what is in its box, or the clipboard when the box is empty, and a paste
  into the box adds without a second tap. The core names the game
  (`core::link`): the shared page's title up to its first ` | `, or the slug
  of the link. A link to a game that is already listed adds nothing.
- The Wishlist lists the newest wish first (the `added` sort), so a game
  lands under the box it was added from. The box shows a pasted link for a
  moment (`LANDING_MS`) before it becomes a game, then gives up the focus so
  the keyboard closes. The game a link named, new or already listed, is
  scrolled to and ringed (`latest`, `state/wish.svelte.ts`).
- A game's `link` is empty or a link to a site in `SITES`, stored as
  `https://<host>/<kind>/<id>/<slug>`; anything else is refused. The game's
  page draws only the link the core gives back, so a restored file cannot
  plant another kind of address. The app never follows the link itself.
- The shelf's styles sit in a closed section, which says how many are
  dropped.
- The default sort of the shelf is the BGG rating, highest
  first, with unrated games last by name. Sorted by fit, it ranks with the
  Tonight score and says why; there is no separate Tonight screen.
- The shelf drops styles with chips, one for each style a game on the shelf
  has, counted among the games that fit the other filters. A dropped style is
  in the filter's `withoutStyles`. Games with no style share a chip of their
  own, whose token is empty, so the counts always add up to the list.
- The BGG rating is typed in and stored, to one decimal from 0 to 10. The app
  never fetches it.
- Tonight (`core::tonight`) offers games that are on the shelf, fit the player
  count, can be finished in the time given and are not disliked. The score is
  the liking, plus bonuses for the occasion, for being best at this count, for
  not having been played in 60 days and for never having been played.
- The first screen is the Collection: the shelf and the analyses that run on
  it. Coverage is one of them, in a closed section, and has no screen of its
  own. An empty place in it is a gap.
- A liking is worded as a rating out of five, never as a phrase.
- Coverage never counts the games it leaves out. When more games fit a place
  than there are places, the core draws them from the seed, weighted by our
  liking (`Liking.weight`), then by the BGG rating, then `UNRATED_WEIGHT`.
  The same seed draws the same games, the shell rolls a new one on each
  visit and on Shuffle, and a game we dislike takes no place.
- A liking is one of five: love, like, ok, mixed, dislike.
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
| `worker` | The Cloudflare Worker that stores shared shelves in KV, cleaning them with the same core |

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
- The manifest's `share_target` opens `./` with `title`, `text` and `url` in
  the query. The router takes them off the address before it reads the hash,
  the app wishes for them once the shelf is open, and the service worker
  never stores a page asked for with a query.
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

## Sharing

- Sharing sits on the merge. A device fetches the stored shelf, merges it with
  its own (`core::share`), and sends the result only when it is ahead. The
  worker merges what it is sent into what it holds, so two devices writing at
  once converge on a later sync.
- A device syncs when the app opens, when it comes back into view, two
  seconds after a change, and once a minute while it is in view. It never
  syncs in the background.
- **A shelf is made only with an invite**, minted with the worker's
  `ADMIN_KEY` secret and used once. The shelf's code, made by the worker, is
  the only key to read and write it. `MOST_SHELVES` in `worker/wrangler.json`
  caps how many exist.
- **The worker stores only what the format names.** Every upload is parsed and
  cleaned by the core: ids are UUIDs, tokens are known, text is short and has
  no control characters, and every key the format does not name is dropped. So
  the worker is deployed before any app that writes a new field, and the
  Pages workflow deploys it first.
- A stored shelf holds at most 1,000 games, 10,000 plays and 10,000
  tombstones, before and after the merge. A stamp more than a day ahead of
  the worker's clock is refused, so no record can be made to win every merge.
  A request body is at most 2 MB, and one address may make 300 requests a
  minute.
- Images travel apart from the shelf. The shared document carries a tag in
  place of each image (`#` and the image's FNV-1a hash); the image is stored
  under that tag once it is a small JPEG, PNG or WebP that the stored shelf
  names. An image the shelf no longer names is deleted as new ones arrive. A
  tag is never kept in a device's shelf or in a backup.
- **A read-only link carries a view code**, the hash of the shelf's code,
  which the worker maps back once a device that holds the shelf's code asks
  for it. A view code reads the shelf and its images and writes nothing. It
  lasts as long as the shelf does.
- A device that opens a read-only link is viewing: the viewed shelf is kept
  apart from its own (`home` › `viewed`), synced on the same schedule and
  never sent, and every control that writes is hidden until the reader
  stops viewing. `session.write()` refuses while viewing. The view code is
  a fact about the device, in `localStorage`.
- The app is built with the worker's address in `SHARE_URL`. Built without
  it, the app has no sharing and asks nothing of the network.
- The KV keys are `invite:<key>`, `shelf:<code>`, `have:<code>` (the tags
  whose images are stored), `image:<code>:<tag>` and `view:<view code>`
  (the shelf's code).
- `worker/src/tonight_ffi.wasm` is copied in by `npm run pack:wasm` in
  `worker` and never tracked. `npm run invite -- new | list | remove <invite>`
  mints, lists and removes invites, given `TONIGHT_URL` and
  `TONIGHT_ADMIN_KEY`; removing an invite deletes its shelf.

## The shelf document (frozen)

`tonightweplay-shelf-v1` is one JSON object:
`{format, games: [...], plays: [...], tombstones: [{id, deleted}]}`.

- A game is `{id, name, status, minPlayers, maxPlayers, bestPlayers,
  badPlayers, minMinutes, maxMinutes, weight, style, cooperative, subcategories,
  liking, occasions, playsBefore, forSale, bggRating, link, added, edited,
  image}`.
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
  They start the worker locally (`wrangler dev`, no Cloudflare account), so
  the build they test is made with `SHARE_URL=http://127.0.0.1:8787`.

## Verification

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace
cargo build --locked -p tonight-ffi --release --target wasm32-unknown-unknown
(cd worker && npm run pack:wasm && npm run check)
cd apps/web && npm run pack:wasm && npm run check \
  && SHARE_URL=http://127.0.0.1:8787 npm run build && npm run test:e2e
```

## Releases

Every push to `main` runs `.github/workflows/pages.yml`: it runs CI, deploys
the worker, builds the site with the worker's address and deploys it to GitHub
Pages. The worker is deployed only when the `CLOUDFLARE_API_TOKEN` and
`CLOUDFLARE_ACCOUNT_ID` secrets are set; without them the site is built
without sharing. The worker accepts requests from `https://<owner>.github.io`
unless the `APP_ORIGINS` variable names other origins. The repository's Pages source must be
set to GitHub Actions.
