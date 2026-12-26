# Santawski 🎅

A Secret Santa draw for groups of friends, with no emails. The organizer opens a room and shares its link; everyone enters with a name; the organizer draws; each person opens their own gift page.

**Live:** https://williamgiorno.dev/santawski (English and Italian)

Started in 2023 in the [Secret-Santawski](https://github.com/Secret-Santawski) organization: frontend by Erik ([@Erikwski](https://github.com/Erikwski)), backend by William. Now a single repository, with the backend rewritten in Rust.

## How it works

One [Cloudflare Worker](https://developers.cloudflare.com/workers/), written in Rust with [`workers-rs`](https://github.com/cloudflare/workers-rs), serves everything under `/santawski`:

| Route | What it does |
|---|---|
| `POST /santawski/api/rooms` | `{name, budget, lang}`: creates a room, answers `{code, token}` |
| `GET /santawski/api/rooms/:code` | what the caller may see; the caller sends `Authorization: Bearer <token>` |
| `POST /santawski/api/rooms/:code/join` | `{name}`: enters the room, or gives back the token of someone already in it |
| `POST /santawski/api/rooms/:code/remove` | `{uid}`: the organizer takes someone out, before the draw |
| `POST /santawski/api/rooms/:code/draw` | the organizer draws, once, with 3 to 50 people |
| `GET /santawski/api/gift?t=<token>` | the gift behind a signed link (also the links sent by email before this version) |
| `/santawski/room/#CODE` | the room page: the invite link, the people, the draw, your gift |
| `/santawski/*` | static site from `public/` (plain HTML, compiled Tailwind CSS, vanilla JS) |

- **Rooms** (`src/object.rs`): one [Durable Object](https://developers.cloudflare.com/durable-objects/) per room, with SQLite-backed storage (free plan). An alarm deletes the room 30 days after it was created. Each request runs alone, so two presses of "draw" make one draw.
- **Rules** (`src/room.rs`): who may enter, remove or draw; names and budgets; what each person may see. No storage or Worker types there, so `cargo test` checks it.
- **Draw** (`src/draw.rs`): shuffles the people and each one gives to the next, so nobody draws themselves. Categories don't repeat until the list runs out.
- **Gift links** (`src/link.rs`): the gift details signed with HMAC-SHA256 and `LINK_SECRET`. Each person gets only their own link, in the room page. The link does not depend on the room: it works after the room is deleted, so the gift page asks people to save it.
- **No email.** Nothing is sent: the room page is the only way to see the draw.
- **Polling:** the room page asks for the state every 3 seconds, only while it is visible and before the draw (no WebSocket).
- **Limits:** 5 rooms created per minute and 30 joins per minute per client IP (Workers rate limiting bindings). Names are trimmed and checked: 1 to 60 characters, no duplicates in a room (case-insensitive), max 50 people. Requests with a body must be JSON.

```
src/        Rust Worker: lib.rs (routes), object.rs (Durable Object), room.rs (rules),
            draw.rs, link.rs, model.rs (request types, languages), categories.json
public/     static site: index, create/, room/, gift/, assets/
wrangler.toml
```

## Local development

Needs Rust with the `wasm32-unknown-unknown` target and Node.js (for `wrangler`).

```bash
cargo test                                   # unit tests: rules, draw, links, names
echo "LINK_SECRET=$(openssl rand -hex 32)" > .dev.vars
npx wrangler dev                             # http://localhost:8787/santawski/
```

## Deploy

Every push to `main` is deployed by [Workers Builds](https://developers.cloudflare.com/workers/ci-cd/builds/), connected to this repository (root directory `/`, deploy command `npx wrangler deploy`). The build runs `scripts/build.sh`, which installs Rust when the build image lacks it.

By hand:

```bash
npx wrangler secret put LINK_SECRET          # once: a long random string
npx wrangler deploy
```

Cloudflare setup: the `williamgiorno.dev` domain on Cloudflare DNS, attached to the Worker as a custom domain. The Worker runs on the free plan: Durable Objects with SQLite storage and rate limiting are included.

### After merging this version

The paid plan was only needed to send email. Once this version is live:

- Email Sending for `williamgiorno.dev` can be disabled on Cloudflare. The SPF, DKIM and DMARC records it created can stay or go.
- The Workers Paid plan can be cancelled only if no other Worker on the account needs it. Check the other Workers first (for example roastingo).
- Keep the `LINK_SECRET` secret: it signs the gift links, old ones included. `SENDER_EMAIL` is gone from `wrangler.toml`.

## License

[MIT](LICENSE)
