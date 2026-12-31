CREATE TABLE portal_stories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  kind VARCHAR(20) NOT NULL CHECK (kind IN ('STUDENT', 'PARENT', 'ALUMNI')),
  body VARCHAR(1000) NOT NULL,
  name VARCHAR(100) NOT NULL,
  detail VARCHAR(100) NOT NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SCHEDULED', 'PUBLISHED', 'ARCHIVED')),
  published_at TIMESTAMPTZ NULL,
  scheduled_at TIMESTAMPTZ NULL,
  created_by_id UUID NOT NULL,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX portal_stories_kind_published_at_idx
  ON portal_stories (kind, published_at DESC, id)
  WHERE deleted_at IS NULL;
CREATE INDEX portal_stories_created_at_idx
  ON portal_stories (created_at DESC, id);

CREATE TRIGGER set_updated_at BEFORE UPDATE ON portal_stories FOR EACH ROW
  WHEN (NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at)
  EXECUTE FUNCTION set_updated_at();

CREATE TABLE portal_works (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  kind VARCHAR(20) NOT NULL CHECK (kind IN ('POEM', 'CALLIGRAPHY', 'SHORT_STORY', 'SCIENCE_PROJECT', 'DRAWING', 'BOOK_REVIEW')),
  title VARCHAR(200) NOT NULL,
  body VARCHAR(6000) NULL,
  image_file_id UUID NULL REFERENCES files(id) ON DELETE RESTRICT,
  image_alt_text VARCHAR(300) NULL,
  student_name VARCHAR(100) NOT NULL,
  class_name VARCHAR(50) NOT NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SCHEDULED', 'PUBLISHED', 'ARCHIVED')),
  published_at TIMESTAMPTZ NULL,
  scheduled_at TIMESTAMPTZ NULL,
  created_by_id UUID NOT NULL,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL,
  CHECK (body IS NOT NULL OR image_file_id IS NOT NULL),
  CHECK ((image_file_id IS NULL) = (image_alt_text IS NULL))
);

CREATE INDEX portal_works_kind_published_at_idx
  ON portal_works (kind, published_at DESC, id)
  WHERE deleted_at IS NULL;
CREATE INDEX portal_works_created_at_idx
  ON portal_works (created_at DESC, id);
CREATE INDEX portal_works_image_file_id_idx
  ON portal_works (image_file_id);

CREATE TRIGGER set_updated_at BEFORE UPDATE ON portal_works FOR EACH ROW
  WHEN (NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at)
  EXECUTE FUNCTION set_updated_at();
