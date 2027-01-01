-- One number per combination. Nothing here belongs to a single player, phone or game.
CREATE TABLE play_counts (
  day TEXT NOT NULL,          -- the counter's date, UTC, 2027-01-31
  debug INTEGER NOT NULL,     -- 1 = debug build
  platform TEXT NOT NULL,     -- android, ios
  app TEXT NOT NULL,          -- app version
  level TEXT NOT NULL,        -- easy, medium, hard
  event TEXT NOT NULL,        -- started, solved, lost, restarted, abandoned
  mistakes INTEGER NOT NULL,  -- 0 to 3
  retry INTEGER NOT NULL,     -- 1 = after a restart of the same puzzle
  n INTEGER NOT NULL,         -- how often
  PRIMARY KEY (day, debug, platform, app, level, event, mistakes, retry)
) WITHOUT ROWID;
