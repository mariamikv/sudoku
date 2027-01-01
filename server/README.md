# Play counter

Receives the optional play counts from the apps and adds them to daily totals, on a free
Cloudflare plan (one Worker, one D1 database). It keeps no single messages, no IP addresses and no
logs. Why and what: [`openspec/changes/add-play-counts`](../openspec/changes/add-play-counts/).

## See how the levels play

```sh
npm run report
```

Needs `npm install` and `npx wrangler login` once. Shares from fewer than about 30 ended first tries
say little.

## Deploy

Once, to create the database:

```sh
npm install
npx wrangler login
npx wrangler d1 create sudoku-play-counts
```

Put the `database_id` it prints into `wrangler.jsonc`, next to `database_name`. Then, and after every
change:

```sh
npx wrangler d1 migrations apply sudoku-play-counts --remote
npm run deploy
```

The address it prints goes into the app builds (see [`android/README.md`](../android/README.md) and
[`ios/README.md`](../ios/README.md)). Installed apps keep the address they were built with, so don't
rename the Worker.

The counter refuses fields and events it doesn't know, and the apps then drop them. When the apps
start sending something new, deploy the counter first.

## Test

```sh
npm test         # in the local Workers runtime, no Cloudflare account needed
npm run check    # types
```
