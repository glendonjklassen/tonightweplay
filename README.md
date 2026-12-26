# Tonight We Play

Tonight We Play keeps a household's game shelf and answers what to play tonight.

- The shelf holds each game's player counts, playing time, weight, style, subcategories, how much we like it and what occasions it suits.
- Each play is logged with its date, the number of players and how long it took.
- The shelf ranks the games that fit the players, the time and the occasion at hand, and says why.
- Gaps shows, for each player count, the places our filler games and main events fill and the ones still empty.
- A backup is one JSON file. Send it to someone and they restore it on their own device, merged with what they already have.

Everything is stored on the device. There is no account and no server.

## Run it

You need Rust with the `wasm32-unknown-unknown` target, and Node 22 or newer.

```sh
cargo build -p tonight-ffi --release --target wasm32-unknown-unknown
cd apps/web
npm ci
npm run pack:wasm
npm run dev
```

## Check it

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cd apps/web && npm run check && npm run build && npm run test:e2e
```

## Reuse the kits

Two crates here know nothing about games and can be installed in another project:

```sh
cargo add --git https://github.com/glendonjklassen/tonightweplay kit-catalogue
cargo add --git https://github.com/glendonjklassen/tonightweplay kit-palette
```

`kit-catalogue` is a string catalogue with a fallback language, named arguments and plurals.
`kit-palette` is a table of colour themes with WCAG contrast checks.

`CLAUDE.md` holds the working rules and the design.
