# Tonight We Play

Tonight We Play keeps a household's game shelf and answers what to play tonight.

- The shelf holds each game's player counts, playing time, weight, style, subcategories, how much we like it and what occasions it suits.
- Each play is logged with the moment it was played.
- The shelf opens sorted by BoardGameGeek rating. Sorted by fit, it ranks the games that fit the players, the time and the occasion at hand, and says why.
- Coverage shows, for each player count, the places our filler games and main events fill and the ones still empty.
- A backup is one JSON file. Send it to someone and they restore it on their own device, merged with what they already have.

- The wishlist holds the games we want, apart from the shelf. "Bought it" moves one to the shelf.
- A shelf can be shared, so every device in a household keeps the same one. A read-only link lets anyone else see it without changing it.

Everything is stored on the device and there is no account. Sharing is optional: it needs a small Cloudflare Worker, set up below, and the app works in full without it.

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
(cd worker && npm ci && npm run pack:wasm && npm run check)
cd apps/web && npm run check && SHARE_URL=http://127.0.0.1:8787 npm run build && npm run test:e2e
```

The browser tests start the worker on this machine. They need no Cloudflare account.

## Set up sharing

Sharing stores a household's shelf in Cloudflare Workers KV. The free plan is enough. A shelf is never stored in this repository.

1. In Cloudflare, create an API token (My Profile, API Tokens, Create Custom Token) with two account permissions: Workers Scripts, Edit and Workers KV Storage, Edit.
2. Store the token and the account id as secrets of the GitHub repository:

   ```sh
   gh secret set CLOUDFLARE_API_TOKEN
   gh secret set CLOUDFLARE_ACCOUNT_ID
   ```

3. Push to `main`. The Pages workflow deploys the worker, creates its KV namespace, and builds the app with the worker's address. The address is printed by the "Deploy the worker" step.
4. Set the admin key, which only you hold. It must be at least 32 characters:

   ```sh
   cd worker
   openssl rand -base64 36
   npx wrangler login
   npx wrangler secret put ADMIN_KEY
   ```

5. Mint an invite for each household. An invite makes one shelf:

   ```sh
   export TONIGHT_URL=https://tonightweplay.<subdomain>.workers.dev
   export TONIGHT_ADMIN_KEY='<the admin key>'
   npm run invite -- new
   ```

   `npm run invite -- list` shows the invites. `npm run invite -- remove <invite>` deletes an invite and its shelf.
6. In the app, open Settings, paste the invite under Sharing and choose "Share this shelf". Copy the link and open it on each other device. The read-only link under it is for anyone who should see the shelf and not change it.

The worker accepts requests from `https://<owner>.github.io`. If the app is served from somewhere else, set the repository variable `APP_ORIGINS` to its origins, separated by commas. `MOST_SHELVES` in `worker/wrangler.json` sets how many shelves may exist; it is 3.

### Shut it down

Each step below works at once and needs no code change. A device keeps its own copy of the shelf and goes on working; its sharing panel says it could not sync.

- **Stop the whole worker.** In the Cloudflare dashboard, open Workers & Pages, `tonightweplay`, Settings, Domains & Routes, and disable the `workers.dev` route. The stored shelves stay, and enabling the route brings the worker back. From a terminal, `npx wrangler delete` in `worker` removes the worker and also leaves the stored shelves.
- **Remove one shelf.** `npm run invite -- remove <invite>` deletes the shelf, its images and its code. Use this when a link has leaked.
- **Stop new shelves only.** `npx wrangler secret delete ADMIN_KEY` in `worker`. Shelves that exist keep syncing, and no invite can be minted or used until a key is set again.

Every push to `main` deploys the worker again, which undoes the first step. To keep it off, delete the `CLOUDFLARE_API_TOKEN` secret of the GitHub repository first; the workflow then skips the worker.

To erase the stored shelves as well, delete the `tonightweplay-shelves` namespace under Storage & Databases, KV. This cannot be undone.

The admin key cannot be read back from Cloudflare. If it is lost, make a new one and run `npx wrangler secret put ADMIN_KEY` again.

## Reuse the kits

Two crates here know nothing about games and can be installed in another project:

```sh
cargo add --git https://github.com/glendonjklassen/tonightweplay kit-catalogue
cargo add --git https://github.com/glendonjklassen/tonightweplay kit-palette
```

`kit-catalogue` is a string catalogue with a fallback language, named arguments and plurals.
`kit-palette` is a table of colour themes with WCAG contrast checks.

`CLAUDE.md` holds the working rules and the design.
