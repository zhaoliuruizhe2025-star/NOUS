, reports AS (
    SELECT 'decision' AS kind, d.id, d.description, d.created_at_ms,
           v.revision, v.description AS revised_text, v.recorded_at_ms, v.reported_date
    FROM decisions d LEFT JOIN decision_outcome_revisions v ON v.decision_id = d.id
    WHERE d.subject_id = (SELECT id FROM owner)
    UNION ALL
    SELECT 'outcome', o.id, o.description, o.created_at_ms,
           v.revision, v.description, v.recorded_at_ms, v.reported_date
    FROM outcomes o JOIN decisions d ON d.id = o.decision_id AND d.subject_id = o.subject_id
    LEFT JOIN decision_outcome_revisions v ON v.outcome_id = o.id
    WHERE o.subject_id = (SELECT id FROM owner)
), report_versions AS (
    SELECT *, max(revision) OVER (PARTITION BY kind, id) AS latest
    FROM reports
), sources(kind, id, text, revision, status, recorded_at_ms, reported_date) AS (
    SELECT 'raw', id, text, 0, 'original', submitted_at_ms, NULL FROM raw
    UNION ALL
    SELECT 'situation', s.id, s.description, coalesce(c.correction_sequence, 0),
           CASE WHEN c.correction_sequence IS NULL THEN 'original' ELSE 'corrected' END,
           coalesce(c.recorded_at_ms, s.created_at_ms), NULL
    FROM situations s LEFT JOIN situation_corrections c ON c.situation_id = s.id
        AND c.subject_id = s.subject_id AND c.correction_sequence = (
            SELECT max(correction_sequence) FROM situation_corrections WHERE situation_id = s.id)
    WHERE s.subject_id = (SELECT id FROM owner)
    UNION ALL
    SELECT 'observation', o.id, o.content, coalesce(c.correction_sequence, 0),
           CASE WHEN c.correction_sequence IS NULL THEN 'original' ELSE 'corrected' END,
           coalesce(c.recorded_at_ms, o.created_at_ms), NULL
    FROM observations o LEFT JOIN observation_corrections c ON c.observation_id = o.id
        AND c.subject_id = o.subject_id AND c.correction_sequence = (
            SELECT max(correction_sequence) FROM observation_corrections WHERE observation_id = o.id)
    WHERE o.subject_id = (SELECT id FROM owner)
    UNION ALL
    SELECT 'thought', t.id, t.content, coalesce(c.correction_sequence, 0),
           CASE WHEN c.correction_sequence IS NULL THEN 'original' ELSE 'corrected' END,
           coalesce(c.recorded_at_ms, t.created_at_ms), NULL
    FROM thoughts t LEFT JOIN thought_corrections c ON c.thought_id = t.id
        AND c.subject_id = t.subject_id AND c.correction_sequence = (
            SELECT max(correction_sequence) FROM thought_corrections WHERE thought_id = t.id)
    WHERE t.subject_id = (SELECT id FROM owner)
    UNION ALL
    SELECT kind, id, coalesce(revised_text, description), coalesce(revision, 0),
           CASE WHEN revision < latest THEN 'historical'
                WHEN revision > 0 THEN 'corrected' ELSE 'original' END,
           coalesce(recorded_at_ms, created_at_ms), reported_date
    FROM report_versions
    UNION ALL
    -- Older reports can be corrected without a revision-zero metadata row.
    SELECT kind, id, description, 0, 'historical', created_at_ms, NULL
    FROM report_versions WHERE revision = 1 AND NOT EXISTS (
        SELECT 1 FROM reports r WHERE r.kind = report_versions.kind
          AND r.id = report_versions.id AND r.revision = 0)
)
