INSERT INTO social_medias (name, base_url)
SELECT platform.name, platform.base_url
FROM (VALUES
    ('Facebook', 'https://www.facebook.com/'),
    ('Instagram', 'https://www.instagram.com/'),
    ('TikTok', 'https://www.tiktok.com/@'),
    ('YouTube', 'https://www.youtube.com/@')
) AS platform (name, base_url)
WHERE NOT EXISTS (
    SELECT 1 FROM social_medias existing WHERE lower(existing.name) = lower(platform.name)
);

ALTER TABLE social_medias ADD CONSTRAINT social_medias_name_key UNIQUE (name);

DELETE FROM school_unit_social_medias WHERE deleted_at IS NOT NULL OR username IS NULL;
ALTER TABLE school_unit_social_medias DROP COLUMN deleted_at;
ALTER TABLE school_unit_social_medias ALTER COLUMN username SET NOT NULL;
ALTER TABLE school_unit_social_medias
    ADD CONSTRAINT school_unit_social_medias_school_unit_id_social_media_id_key UNIQUE (school_unit_id, social_media_id);
DROP INDEX school_unit_social_medias_school_unit_id_idx;
