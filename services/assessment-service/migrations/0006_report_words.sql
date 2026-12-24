DO $$
DECLARE
    old_words TEXT;
BEGIN
    SELECT string_agg(key || ': ' || conduct_scale::text, '; ')
    INTO old_words
    FROM rapor_format_settings;
    IF old_words IS NOT NULL THEN
        RAISE NOTICE 'report words before this migration: %', old_words;
    END IF;
END $$;

UPDATE rapor_format_settings
SET conduct_scale = '[
    {"letter": "A", "label": "Sangat baik"},
    {"letter": "B", "label": "Baik"},
    {"letter": "C", "label": "Cukup"},
    {"letter": "D", "label": "Perlu bimbingan"}
]'::jsonb;
