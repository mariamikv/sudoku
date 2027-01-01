/**
 * The play counter. It adds each event the apps send to a daily total and keeps
 * nothing else: no single messages, no IP addresses, no request headers.
 *
 * Spec: openspec/changes/add-play-counts/specs/play-counts/spec.md
 */

const LEVELS = ["easy", "medium", "hard"];
const EVENTS = ["started", "solved", "lost", "restarted", "abandoned"];
const PLATFORMS = ["android", "ios"];
const MAX_MISTAKES = 3;
const MAX_EVENTS = 25;
const MAX_BYTES = 4096;
/** Two or three numbers of up to two digits: 0.3.0 on Android, 1.0 on iPhone. */
const VERSION = /^\d{1,2}(\.\d{1,2}){1,2}$/;

interface Count {
  level: string;
  event: string;
  mistakes: number;
  retry: boolean;
}

interface Message {
  app: string;
  platform: string;
  debug: boolean;
  counts: Count[];
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    if (new URL(request.url).pathname !== "/v1/counts") return answer(404);
    if (request.method !== "POST") return answer(405);

    const message = parse(await readBody(request));
    if (!message) return answer(400);

    try {
      await add(env.DB, message);
    } catch {
      // For example the free plan's daily limit. The phone keeps the events.
      return answer(503);
    }
    return answer(204);
  },
};

const answer = (status: number) => new Response(null, { status });

/** The body, or `null` once it is longer than any message from the apps. */
async function readBody(request: Request): Promise<string | null> {
  if (!request.body) return null;
  const decoder = new TextDecoder();
  let bytes = 0;
  let text = "";
  for await (const chunk of request.body) {
    bytes += chunk.byteLength;
    if (bytes > MAX_BYTES) return null;
    text += decoder.decode(chunk, { stream: true });
  }
  return text + decoder.decode();
}

/** The message, or `null` unless it is exactly what the apps send. */
function parse(body: string | null): Message | null {
  if (body === null) return null;
  let value: unknown;
  try {
    value = JSON.parse(body);
  } catch {
    return null;
  }
  return isMessage(value) ? value : null;
}

function isMessage(v: unknown): v is Message {
  return (
    hasExactly(v, ["app", "platform", "debug", "counts"]) &&
    typeof v.app === "string" &&
    VERSION.test(v.app) &&
    isOneOf(v.platform, PLATFORMS) &&
    typeof v.debug === "boolean" &&
    Array.isArray(v.counts) &&
    v.counts.length >= 1 &&
    v.counts.length <= MAX_EVENTS &&
    v.counts.every(isCount)
  );
}

function isCount(v: unknown): v is Count {
  return (
    hasExactly(v, ["level", "event", "mistakes", "retry"]) &&
    isOneOf(v.level, LEVELS) &&
    isOneOf(v.event, EVENTS) &&
    Number.isInteger(v.mistakes) &&
    (v.mistakes as number) >= 0 &&
    (v.mistakes as number) <= MAX_MISTAKES &&
    typeof v.retry === "boolean"
  );
}

function hasExactly(v: unknown, keys: string[]): v is Record<string, unknown> {
  if (typeof v !== "object" || v === null || Array.isArray(v)) return false;
  return Object.keys(v).length === keys.length && keys.every((key) => Object.hasOwn(v, key));
}

const isOneOf = (v: unknown, known: string[]) => typeof v === "string" && known.includes(v);

/** Adds every event to its total: all of them, or none if one fails. */
async function add(db: D1Database, { app, platform, debug, counts }: Message): Promise<void> {
  const day = new Date().toISOString().slice(0, 10);
  const statement = db.prepare(
    `INSERT INTO play_counts (day, debug, platform, app, level, event, mistakes, retry, n)
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, 1)
     ON CONFLICT DO UPDATE SET n = n + 1`,
  );
  await db.batch(
    counts.map((c) =>
      statement.bind(day, Number(debug), platform, app, c.level, c.event, c.mistakes, Number(c.retry)),
    ),
  );
}
