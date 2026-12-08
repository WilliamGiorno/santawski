import { draw, validate, type Assignment, type Player } from "./draw";
import categories from "./categories.json";
import template from "./mail.html";

interface Env {
  SITE_URL: string; // e.g. https://williamgiorno.dev/santawski
  SENDER_EMAIL: string; // on a domain onboarded to Cloudflare Email Sending
  EMAIL: SendEmail;
  ASSETS: Fetcher; // frontend/src
  LIMITER: RateLimit;
}

const PREFIX = "/santawski";

const esc = (s: string) => s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

function giftLink(env: Env, a: Assignment, budget: string): string {
  const q = new URLSearchParams({ name: a.gifter.name, receiver: a.receiver.name, category: a.category, budget });
  return `${env.SITE_URL}/giftDetail/?${q}`;
}

function mailHtml(env: Env, a: Assignment, budget: string, organizer: string): string {
  const budgetRow = budget
    ? `<p style="margin:0 0 24px; font-size:16px; color:#ffffff;">Budget massimo: <strong>${esc(budget)}</strong></p>`
    : "";
  return template
    .replaceAll("{{site}}", env.SITE_URL)
    .replaceAll("{{preheader}}", `${esc(organizer)} ha organizzato il Secret Santa: scopri a chi fare il regalo`)
    .replaceAll("{{gifter}}", esc(a.gifter.name))
    .replaceAll("{{organizer}}", esc(organizer))
    .replaceAll("{{budget}}", budgetRow)
    .replaceAll("{{link}}", esc(giftLink(env, a, budget)));
}

const json = (data: unknown, status = 200) =>
  new Response(JSON.stringify(data), { status, headers: { "content-type": "application/json" } });

async function handleDraw(req: Request, env: Env): Promise<Response> {
  const ip = req.headers.get("cf-connecting-ip") ?? "local";
  if (!(await env.LIMITER.limit({ key: ip })).success) return json({ error: "Troppi tentativi, riprova tra un minuto" }, 429);

  const body = await req.json().catch(() => null);
  const error = validate(body);
  if (error) return json({ error }, 400);

  const { players, budget = "" } = body as { players: Player[]; budget?: string };
  const organizer = players[0].name.trim(); // the frontend sends the organizer first
  const assignments = draw(players.map((p) => ({ name: p.name.trim(), email: p.email.trim() })), categories);

  const results = await Promise.allSettled(
    assignments.map((a) =>
      env.EMAIL.send({
        from: { email: env.SENDER_EMAIL, name: "Santawski" },
        to: { email: a.gifter.email, name: a.gifter.name },
        subject: `${organizer} ti ha invitato al Secret Santa 🎅`,
        html: mailHtml(env, a, budget, organizer),
        text: `Ciao ${a.gifter.name},\n${organizer} ti ha messo nel Secret Santa di Natale.\nScopri a chi fare il regalo: ${giftLink(env, a, budget)}`,
      }),
    ),
  );
  const failed = results.flatMap((r, i) => (r.status === "rejected" ? [assignments[i].gifter.email] : []));
  if (failed.length) {
    console.error(results.flatMap((r) => (r.status === "rejected" ? [r.reason?.code ?? "", String(r.reason?.message ?? r.reason)] : [])));
    return json({ error: "Alcune mail non sono partite", failed }, 502);
  }
  return json({ sent: assignments.length });
}

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    const url = new URL(req.url);
    // shortcut: the domain root points here until there is a home page for williamgiorno.dev
    if (url.pathname === "/" || url.pathname === PREFIX) return Response.redirect(`${url.origin}${PREFIX}/`, 302);
    if (!url.pathname.startsWith(`${PREFIX}/`)) return json({ error: "Not found" }, 404);

    const path = url.pathname.slice(PREFIX.length);
    if (path === "/api/draw") return req.method === "POST" ? handleDraw(req, env) : json({ error: "Method not allowed" }, 405);

    // Static frontend: assets live at the root of frontend/src, so strip the prefix and put it back on redirects.
    const res = await env.ASSETS.fetch(new Request(new URL(path + url.search, url.origin), req));
    const location = res.headers.get("location");
    if (location?.startsWith("/")) return Response.redirect(`${url.origin}${PREFIX}${location}`, res.status);
    return res;
  },
};
