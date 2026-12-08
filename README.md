# Santawski 🎅

Secret Santa per gruppi di amici: l'organizzatore inserisce nomi e mail, il sorteggio assegna a ognuno a chi fare il regalo e una categoria, e ognuno riceve una mail con il link alla sua pagina segreta.

**Online:** https://williamgiorno.github.io/santawski

Nato nel 2023 nell'org [Secret-Santawski](https://github.com/Secret-Santawski): frontend di Erik ([@Erikwski](https://github.com/Erikwski)), backend di William.

## Struttura

| Cartella | Cosa | Dove gira |
|---|---|---|
| `frontend/` | HTML + Tailwind + JS, nessun build | GitHub Pages (`frontend/src`) |
| `backend/` | Cloudflare Worker in TypeScript: `POST /api/draw` | `santawski.<account>.workers.dev` |

Il backend non ha database: riceve `{players: [{name, email}], budget}` e mescola i giocatori; ognuno regala al successivo, quindi nessuno pesca sé stesso. Sceglie le categorie da `backend/src/categories.json` e manda le mail con l'API di [Brevo](https://www.brevo.com), gratis fino a 300 al giorno. Le immagini della mail stanno in `frontend/src/mail-img/`.

## Sviluppo locale

```bash
cd backend && npm install && npm test
npm run dev                                         # Worker su http://localhost:8787
cd ../frontend/src && python3 -m http.server 8080   # sito su http://localhost:8080
```

Senza `BREVO_API_KEY` il Worker non manda mail: risponde con i link che avrebbe inviato (dry-run). Per provare l'invio vero, crea `backend/.dev.vars` con `BREVO_API_KEY=...` e `SENDER_EMAIL=...`.

Il CSS di Tailwind è già compilato in `frontend/src/style/taiwind.css`. Se cambi le classi: `cd frontend && npm install && npm run tailwind`.

## Deploy

Con un push su `main`:
- `frontend/**` → workflow `pages.yml` → GitHub Pages
- `backend/**` → workflow `worker.yml` → test e `wrangler deploy`

Configurazione da fare una volta sola:
1. Repo → Settings → Pages → Source: **GitHub Actions**.
2. Segreti del repo: `CLOUDFLARE_API_TOKEN` (template "Edit Cloudflare Workers") e `CLOUDFLARE_ACCOUNT_ID`.
3. Segreti del Worker: `npx wrangler secret put BREVO_API_KEY` e `npx wrangler secret put SENDER_EMAIL` (il mittente verificato su Brevo).
4. Se il sottodominio workers.dev non è `williamgiorno`, aggiorna `API_URL` in `frontend/src/mainCreateSecretSanta.js`.
