import { draw, validate, type Assignment, type Player } from "./draw";
import categories from "./categories.json";
import template from "./mail.html";

interface Env {
  SITE_URL: string; // e.g. https://williamgiorno.github.io/santawski
  ALLOWED_ORIGINS: string; // comma separated
  SENDER_EMAIL?: string;
  BREVO_API_KEY?: string; // absent = dry run: mails are returned, not sent
}

const esc = (s: string) =>
  s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

function giftLink(env: Env, a: Assignment, budget: string): string {
  const q = new URLSearchParams({ name: a.gifter.name, receiver: a.receiver.name, category: a.category, budget });
  return `${env.SITE_URL}/giftDetail/?${q}`;
}

function mailHtml(env: Env, a: Assignment, budget: string): string {
  return template
    .replaceAll("{{site}}", env.SITE_URL)
    .replaceAll("{{gifter}}", esc(a.gifter.name))
    .replaceAll("{{link}}", esc(giftLink(env, a, budget)));
}

async function send(env: Env, to: Player, html: string): Promise<void> {
  const res = await fetch("https://api.brevo.com/v3/smtp/email", {
    method: "POST",
    headers: { "api-key": env.BREVO_API_KEY!, "content-type": "application/json", accept: "application/json" },
    body: JSON.stringify({
      sender: { name: "Santawski", email: env.SENDER_EMAIL },
      to: [{ email: to.email, name: to.name }],
      subject: "Secret Santa!",
      htmlContent: html,
    }),
  });
  if (!res.ok) throw new Error(`Brevo ${res.status}: ${await res.text()}`);
}

export default {
  async fetch(req: Request, env: Env): Promise<Response> {
    const origin = req.headers.get("origin") ?? "";
    const allowed = env.ALLOWED_ORIGINS.split(",").map((o) => o.trim());
    const cors: Record<string, string> = allowed.includes(origin)
      ? { "access-control-allow-origin": origin, "access-control-allow-headers": "content-type", vary: "origin" }
      : {};
    const json = (data: unknown, status = 200) =>
      new Response(JSON.stringify(data), { status, headers: { ...cors, "content-type": "application/json" } });

    const { pathname } = new URL(req.url);
    if (req.method === "OPTIONS") return new Response(null, { status: 204, headers: { ...cors, "access-control-allow-methods": "POST" } });
    if (pathname !== "/api/draw" || req.method !== "POST") return json({ error: "Not found" }, 404);

    const body = await req.json().catch(() => null);
    const error = validate(body);
    if (error) return json({ error }, 400);

    const { players, budget = "" } = body as { players: Player[]; budget?: string };
    const clean = players.map((p) => ({ name: p.name.trim(), email: p.email.trim() }));
    const assignments = draw(clean, categories);

    if (!env.BREVO_API_KEY) {
      return json({ dryRun: true, mails: assignments.map((a) => ({ to: a.gifter.email, link: giftLink(env, a, budget) })) });
    }
    const results = await Promise.allSettled(assignments.map((a) => send(env, a.gifter, mailHtml(env, a, budget))));
    const failed = results.flatMap((r, i) => (r.status === "rejected" ? [assignments[i].gifter.email] : []));
    if (failed.length) {
      console.error(results.filter((r) => r.status === "rejected"));
      return json({ error: "Alcune mail non sono partite", failed }, 502);
    }
    return json({ sent: assignments.length });
  },
};
