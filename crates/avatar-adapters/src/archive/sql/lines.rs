macro_rules! meeting_of_utterance {
    () => {
        "(SELECT meetings.id FROM meetings
          WHERE utterances.started_at BETWEEN meetings.started_at AND meetings.heard_until
          ORDER BY meetings.started_at DESC, meetings.id DESC LIMIT 1)"
    };
}

pub(in crate::archive) const LINES: &str = concat!(
    "
WITH
chosen AS (
    SELECT id, started_at, heard_until FROM meetings
    WHERE :choose = 1 AND id = COALESCE(
        :meeting, (SELECT id FROM meetings ORDER BY started_at DESC, id DESC LIMIT 1))),
voiced_captions AS (
    SELECT ",
    meeting_of_utterance!(),
    " AS meeting, utterances.voice AS voice,
           attributions.speaker AS speaker, COUNT(*) AS spoken
    FROM attributions JOIN utterances ON utterances.id = attributions.utterance_id
    WHERE attributions.speaker IS NOT NULL AND utterances.voice_kind = 'cluster'
    GROUP BY meeting, utterances.voice, attributions.speaker),
majority AS (
    SELECT meeting, voice, MIN(speaker) AS speaker FROM voiced_captions AS candidate
    WHERE spoken = (
        SELECT MAX(spoken) FROM voiced_captions AS rival
        WHERE rival.meeting = candidate.meeting AND rival.voice = candidate.voice)
    GROUP BY meeting, voice HAVING COUNT(*) = 1)
SELECT id, started_at, ended_at, source, text, speaker, speaker_source, audience, meeting
FROM (
    SELECT placed.id AS id, placed.started_at AS started_at, placed.ended_at AS ended_at,
        placed.source AS source, placed.text AS text,
        CASE WHEN placed.voice_kind = 'enrolled' THEN placed.voice
             WHEN placed.attributed IS NOT NULL THEN placed.attributed
             WHEN majority.speaker IS NOT NULL THEN majority.speaker
             WHEN placed.voice_kind = 'cluster' THEN placed.voice END AS speaker,
        CASE WHEN placed.voice_kind = 'enrolled' THEN 'voice'
             WHEN placed.attributed IS NOT NULL THEN 'captions'
             WHEN majority.speaker IS NOT NULL THEN 'captions_by_voice'
             WHEN placed.voice_kind = 'cluster' THEN 'voice_label' END AS speaker_source,
        placed.audience AS audience, placed.meeting AS meeting
    FROM (
        SELECT utterances.id AS id, utterances.started_at AS started_at,
            utterances.ended_at AS ended_at, utterances.source AS source,
            utterances.text AS text, utterances.voice AS voice,
            utterances.voice_kind AS voice_kind, attributions.speaker AS attributed,
            attributions.audience AS audience, ",
    meeting_of_utterance!(),
    " AS meeting
        FROM utterances LEFT JOIN attributions ON attributions.utterance_id = utterances.id
        WHERE (:since IS NULL OR utterances.started_at >= :since)
          AND (:until IS NULL OR utterances.started_at <= :until)
          AND (:source IS NULL OR utterances.source = :source)
          AND (:search IS NULL OR utterances.id IN (
              SELECT rowid FROM utterance_search WHERE utterance_search MATCH :search))
          AND (:choose = 0 OR utterances.started_at
              BETWEEN (SELECT started_at FROM chosen) AND (SELECT heard_until FROM chosen))
    ) AS placed
    LEFT JOIN majority ON majority.meeting = placed.meeting
        AND majority.voice = placed.voice AND placed.voice_kind = 'cluster')
WHERE (:speaker IS NULL OR casefold(speaker) = casefold(:speaker))
  AND (:choose = 0 OR meeting IN (SELECT id FROM chosen))
ORDER BY started_at DESC, id DESC LIMIT :limit"
);
