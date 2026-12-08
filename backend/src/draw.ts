export interface Player {
  name: string;
  email: string;
}

export interface Assignment {
  gifter: Player;
  receiver: Player;
  category: string;
}

export type Rand = (max: number) => number; // integer in [0, max)

export const cryptoRand: Rand = (max) => {
  // shortcut: tiny modulo bias, irrelevant for a few dozen players
  return crypto.getRandomValues(new Uint32Array(1))[0] % max;
};

// Shuffle, then each player gifts the next one: a single cycle, so nobody draws themselves.
export function draw(players: Player[], categories: string[], rand: Rand = cryptoRand): Assignment[] {
  const p = [...players];
  for (let i = p.length - 1; i > 0; i--) {
    const j = rand(i + 1);
    [p[i], p[j]] = [p[j], p[i]];
  }
  let pool: string[] = [];
  return p.map((gifter, i) => {
    if (!pool.length) pool = [...categories];
    const category = pool.splice(rand(pool.length), 1)[0];
    return { gifter, receiver: p[(i + 1) % p.length], category };
  });
}

const EMAIL = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

// Returns an error message, or null when the input is valid.
export function validate(body: unknown): string | null {
  const players = (body as { players?: unknown })?.players;
  if (!Array.isArray(players) || players.length < 3 || players.length > 50)
    return "Servono da 3 a 50 partecipanti";
  const emails = new Set<string>();
  for (const pl of players) {
    if (typeof pl?.name !== "string" || !pl.name.trim() || pl.name.length > 60) return "Nome non valido";
    if (typeof pl?.email !== "string" || !EMAIL.test(pl.email) || pl.email.length > 254) return `Mail non valida: ${pl.name}`;
    emails.add(pl.email.toLowerCase());
  }
  if (emails.size !== players.length) return "Ci sono mail ripetute";
  const budget = (body as { budget?: unknown }).budget;
  if (budget !== undefined && budget !== "" && (typeof budget !== "string" || budget.length > 20)) return "Budget non valido";
  return null;
}
