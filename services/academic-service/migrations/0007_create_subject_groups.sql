CREATE TABLE subject_groups (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(120) NOT NULL,
    sort_order INTEGER NOT NULL CHECK (sort_order >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    deleted_at TIMESTAMPTZ
);

CREATE UNIQUE INDEX subject_groups_name_active_key
    ON subject_groups (LOWER(name))
    WHERE deleted_at IS NULL;

CREATE TRIGGER set_updated_at BEFORE UPDATE ON subject_groups FOR EACH ROW
    WHEN (NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at)
    EXECUTE FUNCTION set_updated_at();

ALTER TABLE subjects
    ADD COLUMN group_id UUID REFERENCES subject_groups(id) ON DELETE RESTRICT ON UPDATE CASCADE,
    ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0 CHECK (sort_order >= 0);

CREATE INDEX subjects_group_id_idx ON subjects (group_id);

WITH report_card (name, group_name, place) AS (
    VALUES
        ('al-qur''an hadits', 'Pendidikan Agama Islam', 1),
        ('akidah akhlak', 'Pendidikan Agama Islam', 2),
        ('fikih', 'Pendidikan Agama Islam', 3),
        ('sejarah kebudayaan islam', 'Pendidikan Agama Islam', 4),
        ('bahasa arab', NULL, 5),
        ('pendidikan pancasila dan kewarganegaraan', NULL, 6),
        ('bahasa indonesia', NULL, 7),
        ('matematika', NULL, 8),
        ('ilmu pengetahuan alam', NULL, 9),
        ('ilmu pengetahuan sosial', NULL, 10),
        ('bahasa inggris', NULL, 11),
        ('pendidikan jasmani, olahraga, dan kesehatan', NULL, 12),
        ('informatika', NULL, 13),
        ('seni dan budaya', NULL, 14),
        ('prakarya', NULL, 15),
        ('bahasa sunda', 'Muatan Lokal', 16),
        ('tahfidz', 'Muatan Lokal', 17)
),
placed AS (
    SELECT s.id,
           CASE WHEN r.name IS NULL THEN 'Mapel Kepesantrenan' ELSE r.group_name END AS group_name,
           COALESCE(
               r.place,
               17 + ROW_NUMBER() OVER (
                   PARTITION BY r.name IS NULL
                   ORDER BY s.name COLLATE "id-x-icu", s.name, s.id
               )
           )::integer AS place
    FROM subjects s
    LEFT JOIN report_card r
        ON r.name = REPLACE(LOWER(BTRIM(s.name)), 'fiqih', 'fikih')
),
new_groups AS (
    INSERT INTO subject_groups (name, sort_order)
    SELECT group_name, MIN(place)
    FROM placed
    WHERE group_name IS NOT NULL
    GROUP BY group_name
    RETURNING id, name
)
UPDATE subjects
SET group_id = new_groups.id,
    sort_order = placed.place
FROM placed
LEFT JOIN new_groups ON new_groups.name = placed.group_name
WHERE subjects.id = placed.id;
