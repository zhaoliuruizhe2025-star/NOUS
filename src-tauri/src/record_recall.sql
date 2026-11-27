, matches AS (
    SELECT *, instr(lower(text), lower(?1)) AS position
    FROM sources
), excerpts AS (
    SELECT *, max(1, position - 36) AS start_at,
              position + length(?1) + 54 AS end_at
    FROM matches WHERE position > 0
)
SELECT kind, id, revision, status, recorded_at_ms, reported_date,
       substr(text, start_at, end_at - start_at) AS excerpt,
       start_at > 1 AS omitted_before, end_at <= length(text) AS omitted_after
FROM excerpts
ORDER BY recorded_at_ms DESC, kind, id, revision DESC
LIMIT ?2
