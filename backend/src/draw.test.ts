import { describe, expect, it } from "vitest";
import { draw, validate } from "./draw";
import categories from "./categories.json";

const players = Array.from({ length: 7 }, (_, i) => ({ name: `P${i}`, email: `p${i}@x.it` }));

describe("draw", () => {
  it("everyone gives and receives once, never to themselves", () => {
    for (let run = 0; run < 500; run++) {
      const a = draw(players, categories);
      expect(a).toHaveLength(players.length);
      expect(new Set(a.map((x) => x.gifter.email)).size).toBe(players.length);
      expect(new Set(a.map((x) => x.receiver.email)).size).toBe(players.length);
      for (const x of a) {
        expect(x.receiver.email).not.toBe(x.gifter.email);
        expect(categories).toContain(x.category);
      }
    }
  });

  it("categories do not repeat until the pool is exhausted", () => {
    const many = Array.from({ length: categories.length }, (_, i) => ({ name: `P${i}`, email: `p${i}@x.it` }));
    expect(new Set(draw(many, categories).map((x) => x.category)).size).toBe(categories.length);
  });
});

describe("validate", () => {
  it("accepts a valid group", () => expect(validate({ players: players.slice(0, 3), budget: "20€" })).toBeNull());
  it("rejects too few players", () => expect(validate({ players: players.slice(0, 2) })).not.toBeNull());
  it("rejects bad emails", () => expect(validate({ players: [...players.slice(0, 2), { name: "X", email: "nope" }] })).not.toBeNull());
  it("rejects duplicate emails", () => expect(validate({ players: [...players.slice(0, 2), { name: "X", email: "P0@x.it" }] })).not.toBeNull());
  it("rejects garbage", () => expect(validate(null)).not.toBeNull());
});
