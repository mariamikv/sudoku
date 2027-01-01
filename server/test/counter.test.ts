import { applyD1Migrations, env, SELF } from "cloudflare:test";
import { beforeEach, describe, expect, it } from "vitest";
import fromPhone from "../../core/sudoku-core/tests/fixtures/play_counts_message.json?raw";

const URL_COUNTS = "https://counter.test/v1/counts";

const post = (body: string, headers: Record<string, string> = {}) =>
  SELF.fetch(URL_COUNTS, { method: "POST", body, headers });

const count = (change = {}) => ({ level: "hard", event: "solved", mistakes: 1, retry: false, ...change });
const message = (change = {}) => ({ app: "0.3.0", platform: "android", debug: false, counts: [count()], ...change });

const rows = async () => (await env.DB.prepare("SELECT * FROM play_counts ORDER BY level, event, app").all()).results;

beforeEach(async () => {
  await applyD1Migrations(env.DB, env.MIGRATIONS);
  await env.DB.exec("DELETE FROM play_counts");
});

describe("a good message", () => {
  it("adds a total under the counter's own date", async () => {
    const before = new Date().toISOString().slice(0, 10);
    const response = await post(JSON.stringify(message()));
    const after = new Date().toISOString().slice(0, 10);
    expect(response.status).toBe(204);
    const [row, ...rest] = await rows();
    expect(rest).toEqual([]);
    expect([before, after]).toContain(row.day);
    // Exactly these columns: nothing about the sender.
    expect({ ...row, day: "today" }).toEqual({
      day: "today", debug: 0, platform: "android", app: "0.3.0",
      level: "hard", event: "solved", mistakes: 1, retry: 0, n: 1,
    });
  });

  it("adds equal events from two senders to one number", async () => {
    await post(JSON.stringify(message()), { "cf-connecting-ip": "192.0.2.1" });
    await post(JSON.stringify(message()), { "cf-connecting-ip": "192.0.2.2" });
    expect((await rows()).map((r) => r.n)).toEqual([2]);
  });

  it("adds equal events within one message", async () => {
    await post(JSON.stringify(message({ counts: [count(), count(), count({ retry: true })] })));
    expect((await rows()).map((r) => [r.retry, r.n])).toEqual([[0, 2], [1, 1]]);
  });

  it("is accepted as the engine writes it", async () => {
    expect((await post(fromPhone)).status).toBe(204);
    expect((await rows()).map((r) => r.event)).toEqual(["lost", "restarted", "solved", "started"]);
  });

  it("may come from a two-part version, as on iPhone", async () => {
    expect((await post(JSON.stringify(message({ app: "1.0", platform: "ios" })))).status).toBe(204);
  });

  it("keeps debug builds apart", async () => {
    await post(JSON.stringify(message({ debug: true })));
    expect((await rows())[0].debug).toBe(1);
  });

  it("may hold 25 events", async () => {
    expect((await post(JSON.stringify(message({ counts: Array(25).fill(count()) })))).status).toBe(204);
    expect((await rows())[0].n).toBe(25);
  });
});

describe("a bad message is refused and changes nothing", () => {
  const bad: Record<string, string> = {
    "not JSON": "hello",
    "empty": "",
    "null": "null",
    "a list": "[]",
    "an unknown level next to a valid event": JSON.stringify(message({ counts: [count(), count({ level: "expert" })] })),
    "an unknown event": JSON.stringify(message({ counts: [count({ event: "paused" })] })),
    "four mistakes": JSON.stringify(message({ counts: [count({ mistakes: 4 })] })),
    "half a mistake": JSON.stringify(message({ counts: [count({ mistakes: 0.5 })] })),
    "negative mistakes": JSON.stringify(message({ counts: [count({ mistakes: -1 })] })),
    "mistakes as text": JSON.stringify(message({ counts: [count({ mistakes: "1" })] })),
    "retry as a number": JSON.stringify(message({ counts: [count({ retry: 1 })] })),
    "retry missing": JSON.stringify(message({ counts: [{ level: "hard", event: "solved", mistakes: 1 }] })),
    "events that are not a list": JSON.stringify(message({ counts: { 0: count(), length: 1 } })),
    "an event that is null": JSON.stringify(message({ counts: [null] })),
    "a version as a number": JSON.stringify(message({ app: 1.0 })),
    "debug missing": JSON.stringify({ app: "0.3.0", platform: "android", counts: [count()] }),
    "an unknown platform": JSON.stringify(message({ platform: "web" })),
    "a level from the prototype": JSON.stringify(message({ counts: [count({ level: "constructor" })] })),
    "a version that is text": JSON.stringify(message({ app: "latest" })),
    "a version with long numbers": JSON.stringify(message({ app: "1.234567.8" })),
    "a version with a line break": JSON.stringify(message({ app: "0.3.0\n" })),
    "an extra field": JSON.stringify(message({ player: "abc" })),
    "an extra field in an event": JSON.stringify(message({ counts: [count({ id: 7 })] })),
    "no events": JSON.stringify(message({ counts: [] })),
    "26 events": JSON.stringify(message({ counts: Array(26).fill(count()) })),
    "more than 4 KB": JSON.stringify(message()) + " ".repeat(4096),
  };
  it.each(Object.entries(bad))("%s", async (_name, body) => {
    expect((await post(body)).status).toBe(400);
    expect(await rows()).toEqual([]);
  });
});

describe("other requests", () => {
  it("GET is not allowed", async () => {
    expect((await SELF.fetch(URL_COUNTS)).status).toBe(405);
  });
  it("other paths do not exist", async () => {
    expect((await SELF.fetch("https://counter.test/", { method: "POST", body: "{}" })).status).toBe(404);
  });
  it("a database problem asks the phone to try again later", async () => {
    await env.DB.exec("ALTER TABLE play_counts RENAME TO hidden");
    const response = await post(JSON.stringify(message()));
    await env.DB.exec("ALTER TABLE hidden RENAME TO play_counts");
    expect(response.status).toBe(503);
  });
});
