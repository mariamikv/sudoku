-- How the levels play, from release builds only. Show it with: npm run report
--
-- Solved, Lost and Gave up are first tries. Gave up = replaced by a new game, or
-- restarted before the third mistake (a restart after it is already in Lost).
-- Below about 30 ended first tries, a level's share says little.
CREATE VIEW report AS
WITH totals AS (
  SELECT
    level,
    SUM(CASE WHEN event = 'started' THEN n ELSE 0 END) AS started,
    SUM(CASE WHEN event = 'solved' AND retry = 0 THEN n ELSE 0 END) AS solved,
    SUM(CASE WHEN event = 'lost' AND retry = 0 THEN n ELSE 0 END) AS lost,
    SUM(CASE
      WHEN retry = 0 AND (event = 'abandoned' OR (event = 'restarted' AND mistakes < 3)) THEN n
      ELSE 0
    END) AS gave_up,
    SUM(CASE WHEN event = 'solved' AND retry = 1 THEN n ELSE 0 END) AS solved_later,
    SUM(CASE WHEN event = 'solved' AND retry = 0 THEN n * mistakes ELSE 0 END) AS mistakes
  FROM play_counts
  WHERE debug = 0
  GROUP BY level
),
levels AS (
  SELECT 1 AS place, 'easy' AS level, 'Easy' AS name
  UNION ALL SELECT 2, 'medium', 'Medium'
  UNION ALL SELECT 3, 'hard', 'Hard'
)
SELECT
  name AS "Level",
  COALESCE(started, 0) AS "Started",
  COALESCE(solved, 0) AS "Solved",
  COALESCE(lost, 0) AS "Lost",
  COALESCE(gave_up, 0) AS "Gave up",
  CAST(ROUND(100.0 * solved / NULLIF(solved + lost + gave_up, 0)) AS INTEGER) || ' %' AS "Solved on the first try",
  COALESCE(solved_later, 0) AS "Solved after a restart",
  ROUND(1.0 * mistakes / NULLIF(solved, 0), 1) AS "Mistakes when solved"
FROM levels
LEFT JOIN totals USING (level)
ORDER BY place;
