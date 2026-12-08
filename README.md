# Santawski 🎅

Secret Santa per gruppi di amici: l'organizzatore inserisce nomi e mail, il sorteggio assegna a ognuno a chi fare il regalo e una categoria, e ognuno riceve una mail con il link alla sua pagina segreta.

**Online:** https://williamgiorno.dev/santawski

Nato nel 2023 nell'org [Secret-Santawski](https://github.com/Secret-Santawski): frontend di Erik ([@Erikwski](https://github.com/Erikwski)), backend di William.

## Struttura

Un solo Cloudflare Worker (`backend/`) serve tutto sotto `williamgiorno.dev/santawski`:

| Percorso | Cosa |
|---|---|
| `/santawski/api/draw` | `POST {players: [{name, email}], budget}`: sorteggio e mail (`backend/src/`) |
| `/santawski/*` | il sito statico in `frontend/src` (HTML + Tailwind + JS, nessun build) |

Il backend non ha database. Mescola i giocatori e ognuno regala al successivo, quindi nessuno pesca sé stesso. Sceglie le categorie da `backend/src/categories.json` e manda le mail con il **Cloudflare Email Service** da `santawski@williamgiorno.dev`. È limitato a 3 sorteggi al minuto per IP. Le immagini della mail stanno in `frontend/src/mail-img/`.

## Sviluppo locale

```bash
cd backend && npm install && npm test
npm run dev        # sito e API su http://localhost:8787/santawski/
```

In locale le mail non partono: wrangler le salva in `backend/.wrangler/tmp/email/` e scrive il percorso nel terminale.

Il CSS di Tailwind è già compilato in `frontend/src/style/taiwind.css`. Se cambi le classi: `cd frontend && npm install && npm run tailwind`.

## Deploy

Ogni push su `main` viene pubblicato da **Cloudflare Workers Builds**, collegato al repo con root directory `backend` e comando `npx wrangler deploy`. GitHub Actions esegue solo i test (`.github/workflows/test.yml`).

Configurazione su Cloudflare, già fatta:
- dominio `williamgiorno.dev` sul DNS di Cloudflare, agganciato al Worker come custom domain (`wrangler.toml`);
- Email Sending attivo sul dominio (`npx wrangler email sending enable williamgiorno.dev`), con i record SPF, DKIM e DMARC creati da Cloudflare;
- piano Workers Paid, necessario per mandare mail a chiunque, con un tetto di spesa di 1 $ su Workers e Durable Objects.
