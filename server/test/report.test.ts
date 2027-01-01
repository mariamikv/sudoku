import { applyD1Migrations, env } from "cloudflare:test";
import { beforeEach, expect, it } from "vitest";
import { scripts } from "../package.json";

type Total = [level: string, event: string, mistakes: number, retry: number, n: number];

const store = async (totals: Total[], debug = 0, day = "2027-01-31") => {
  for (const [level, event, mistakes, retry, n] of totals) {
    await env.DB.prepare("INSERT INTO play_counts VALUES (?, ?, 'android', '0.3.0', ?, ?, ?, ?, ?)")
      .bind(day, debug, level, event, mistakes, retry, n)
      .run();
  }
};
/** The query `npm run report` sends. Only --command prints rows; --file prints statistics. */
const query = /--remote --command "(.+)"$/.exec(scripts.report)?.[1] ?? "";
const run = async () => (await env.DB.prepare(query).all()).results;
const hard = async () => (await run())[2];

beforeEach(async () => {
  await applyD1Migrations(env.DB, env.MIGRATIONS);
  await env.DB.exec("DELETE FROM play_counts");
});

it("shows the three levels in order, with zeros and no share before anyone plays", async () => {
  const empty = {
    Started: 0, Solved: 0, Lost: 0, "Gave up": 0,
    "Solved on the first try": null, "Solved after a restart": 0, "Mistakes when solved": null,
  };
  expect(await run()).toEqual([
    { Level: "Easy", ...empty },
    { Level: "Medium", ...empty },
    { Level: "Hard", ...empty },
  ]);
});

it("counts giving up as abandoned or restarted during play", async () => {
  await store([
    ["hard", "started", 0, 0, 45],
    ["hard", "solved", 0, 0, 4],
    ["hard", "solved", 2, 0, 6],
    ["hard", "lost", 3, 0, 20],
    ["hard", "abandoned", 1, 0, 6],
    ["hard", "restarted", 2, 0, 4],
  ]);
  expect(await hard()).toEqual({
    Level: "Hard", Started: 45, Solved: 10, Lost: 20, "Gave up": 10,
    "Solved on the first try": "25 %", "Solved after a restart": 0, "Mistakes when solved": 1.2,
  });
});

it("a loss, a restart and a solve are one lost first try and one solved retry", async () => {
  await store([
    ["hard", "started", 0, 0, 1],
    ["hard", "lost", 3, 0, 1],
    ["hard", "restarted", 3, 0, 1],
    ["hard", "solved", 0, 1, 1],
  ]);
  expect(await hard()).toMatchObject({
    Solved: 0, Lost: 1, "Gave up": 0, "Solved on the first try": "0 %",
    "Solved after a restart": 1, "Mistakes when solved": null,
  });
});

it("leaves retries out of lost and gave up", async () => {
  await store([["hard", "lost", 3, 1, 5], ["hard", "abandoned", 0, 1, 5], ["hard", "restarted", 1, 1, 5]]);
  expect(await hard()).toMatchObject({ Lost: 0, "Gave up": 0 });
});

it("adds up days and leaves debug builds out", async () => {
  await store([["hard", "started", 0, 0, 2]]);
  await store([["hard", "started", 0, 0, 3]], 0, "2027-02-01");
  await store([["hard", "started", 0, 0, 100]], 1);
  expect(await hard()).toMatchObject({ Started: 5 });
});
