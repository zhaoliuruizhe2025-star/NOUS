, cues AS (
    SELECT value AS word FROM json_each(?1)
)
SELECT kind, id, text, revision, status, recorded_at_ms, reported_date
FROM sources s
WHERE instr(lower(s.text), lower(?2)) = 0
  AND EXISTS (SELECT 1 FROM cues WHERE instr(lower(s.text), word) > 0)
ORDER BY recorded_at_ms DESC, kind, id, revision DESC
LIMIT ?3
