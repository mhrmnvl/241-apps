WITH found AS (
  SELECT 'unreadable' AS kind, 'letterhead' AS query, 'outgoing_letters' AS "table", id FROM outgoing_letters
  WHERE jsonb_typeof(letterhead_snapshot) <> 'null'
    AND NOT letterhead_snapshot ?& ARRAY['institutionCode','defaultCity','arabicInstitutionName','institutionTitle','addressLines','closingMottoArabic']
  UNION ALL
  SELECT 'unreadable' AS kind, 'signer', 'outgoing_letters', id FROM outgoing_letters
  WHERE jsonb_typeof(signer_snapshot) <> 'null' AND NOT signer_snapshot ?& ARRAY['name','title']
  UNION ALL
  SELECT 'unreadable' AS kind, 'decree of a letter', 'outgoing_letters', id FROM outgoing_letters
  WHERE jsonb_typeof(decree_sections) <> 'null' AND NOT decree_sections ?& ARRAY['headerTitle','aboutTitle','decisions']
  UNION ALL
  SELECT 'unreadable' AS kind, 'decree of a template', 'letter_templates', id FROM letter_templates
  WHERE jsonb_typeof(decree_sections) <> 'null' AND NOT decree_sections ?& ARRAY['headerTitle','aboutTitle','decisions']
)
SELECT kind, query, "table", id FROM found ORDER BY query, id;

WITH generated AS (
  SELECT 'rejected' AS kind, 'CHECK (last_number >= 0)' AS query, 'incoming_agenda_counters' AS "table", row_id FROM (SELECT id::text AS row_id FROM "incoming_agenda_counters" WHERE ((last_number >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (year >= 2000 AND year <= 2100)' AS query, 'incoming_agenda_counters' AS "table", row_id FROM (SELECT id::text AS row_id FROM "incoming_agenda_counters" WHERE ((year >= 2000 AND year <= 2100)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (sequence_padding >= 1 AND sequence_padding <= 8)' AS query, 'letter_categories' AS "table", row_id FROM (SELECT id::text AS row_id FROM "letter_categories" WHERE ((sequence_padding >= 1 AND sequence_padding <= 8)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (last_number >= 0)' AS query, 'letter_sequence_counters' AS "table", row_id FROM (SELECT id::text AS row_id FROM "letter_sequence_counters" WHERE ((last_number >= 0)) IS FALSE) x
  UNION ALL
  SELECT 'rejected' AS kind, 'CHECK (year >= 2000 AND year <= 2100)' AS query, 'letter_sequence_counters' AS "table", row_id FROM (SELECT id::text AS row_id FROM "letter_sequence_counters" WHERE ((year >= 2000 AND year <= 2100)) IS FALSE) x
)
SELECT kind, query, "table", row_id FROM generated ORDER BY kind, "table", query, row_id;
