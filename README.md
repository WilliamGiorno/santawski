# Santawski 🎅

A Secret Santa draw for groups of friends. The organizer enters everyone's name and email; each player gets an email with a private link that shows who they give a gift to and a gift category.

**Live:** https://williamgiorno.dev/santawski (English and Italian)

Started in 2023 in the [Secret-Santawski](https://github.com/Secret-Santawski) organization: frontend by Erik ([@Erikwski](https://github.com/Erikwski)), backend by William. Now a single repository, with the backend rewritten in Rust.

## How it works

One [Cloudflare Worker](https://developers.cloudflare.com/workers/), written in Rust with [`workers-rs`](https://github.com/cloudflare/workers-rs), serves everything under `/santawski`:

| Route | What it does |
|---|---|
| `POST /santawski/api/draw` | `{players: [{name, email}], budget, lang}`: runs the draw and emails every player |
| `GET /santawski/api/gift?t=<token>` | returns the gift behind a signed link |
| `/santawski/*` | static site from `public/` (plain HTML, compiled Tailwind CSS, vanilla JS) |

- **Draw** (`src/draw.rs`): shuffles the players and each one gives to the next, so nobody draws themselves. Categories don't repeat until the list runs out.
- **No database.** Each gift link carries the gift details signed with HMAC-SHA256 (`src/link.rs`): links can't be forged or edited, and nothing is stored.
- **Email** (`src/mail.rs`, `src/mail.html`): sent with Cloudflare Email Sending from `santawski@williamgiorno.dev`, in the organizer's language.
- **Abuse limit:** 3 draws per minute per IP (Workers rate limiting binding).

```
src/        Rust Worker (lib.rs routes, draw, link, mail, model)
public/     static site: index, create/, gift/, assets/
wrangler.toml
```

## Local development

Needs Rust with the `wasm32-unknown-unknown` target and Node.js (for `wrangler`).

```bash
cargo test                                   # unit tests
echo "LINK_SECRET=$(openssl rand -hex 32)" > .dev.vars
npx wrangler dev                             # http://localhost:8787/santawski/
```

Locally no email leaves the machine: wrangler saves each one under `.wrangler/tmp/email/` and prints the path.

## Deploy

Every push to `main` is deployed by [Workers Builds](https://developers.cloudflare.com/workers/ci-cd/builds/), connected to this repository (root directory `/`, deploy command `npx wrangler deploy`). The build runs `scripts/build.sh`, which installs Rust when the build image lacks it.

By hand:

```bash
npx wrangler secret put LINK_SECRET          # once: a long random string
npx wrangler deploy
```

Cloudflare setup: the `williamgiorno.dev` domain on Cloudflare DNS, attached to the Worker as a custom domain; Email Sending enabled on the domain (`npx wrangler email sending enable williamgiorno.dev`), which creates the SPF, DKIM and DMARC records; Workers Paid plan, needed to email any address.

## License

[MIT](LICENSE)
