CREATE TABLE file_categories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(50) NOT NULL UNIQUE,
  name VARCHAR(100) NOT NULL,
  description TEXT NULL,
  is_system BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE files (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  category_id UUID NULL REFERENCES file_categories(id) ON DELETE SET NULL,
  uploaded_by UUID NULL,
  filename VARCHAR(255) NOT NULL,
  original_name VARCHAR(255) NOT NULL,
  mime_type VARCHAR(100) NOT NULL,
  size_bytes INTEGER NOT NULL CHECK (size_bytes > 0),
  storage_key VARCHAR(500) NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX files_category_id_idx ON files (category_id);
CREATE INDEX files_deleted_at_idx ON files (deleted_at);
CREATE INDEX files_storage_key_idx ON files (storage_key);

CREATE TABLE portal_post_categories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL,
  slug VARCHAR(120) NOT NULL,
  description TEXT NULL,
  is_active BOOLEAN NOT NULL DEFAULT TRUE,
  display_order INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX portal_post_categories_slug_active_key
  ON portal_post_categories (slug)
  WHERE deleted_at IS NULL;

CREATE TABLE portal_posts (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  type VARCHAR(20) NOT NULL CHECK (type IN ('BERITA', 'ARTIKEL', 'PENGUMUMAN')),
  title VARCHAR(200) NOT NULL,
  slug VARCHAR(220) NOT NULL,
  summary VARCHAR(500) NOT NULL,
  body TEXT NOT NULL,
  cover_file_id UUID NULL REFERENCES files(id) ON DELETE SET NULL,
  cover_alt_text VARCHAR(300) NULL,
  category_id UUID NULL REFERENCES portal_post_categories(id) ON DELETE SET NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SCHEDULED', 'PUBLISHED', 'ARCHIVED')),
  published_at TIMESTAMPTZ NULL,
  scheduled_at TIMESTAMPTZ NULL,
  expires_at TIMESTAMPTZ NULL,
  attachment_file_id UUID NULL REFERENCES files(id) ON DELETE SET NULL,
  pinned_at TIMESTAMPTZ NULL,
  meta_title VARCHAR(200) NULL,
  meta_description VARCHAR(300) NULL,
  author_id UUID NOT NULL,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ NULL,
  CONSTRAINT portal_posts_type_slug_key UNIQUE (type, slug)
);

CREATE INDEX portal_posts_type_status_published_at_idx
  ON portal_posts (type, status, published_at);
CREATE INDEX portal_posts_type_pinned_published_at_idx
  ON portal_posts (type, pinned_at, published_at);
CREATE INDEX portal_posts_deleted_at_idx ON portal_posts (deleted_at);

CREATE TABLE portal_post_slug_history (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  post_id UUID NOT NULL REFERENCES portal_posts(id) ON DELETE CASCADE,
  type VARCHAR(20) NOT NULL CHECK (type IN ('BERITA', 'ARTIKEL', 'PENGUMUMAN')),
  slug VARCHAR(220) NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CONSTRAINT portal_post_slug_history_type_slug_key UNIQUE (type, slug)
);

CREATE INDEX portal_post_slug_history_post_id_idx
  ON portal_post_slug_history (post_id);

CREATE TABLE portal_tags (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(60) NOT NULL,
  slug VARCHAR(80) NOT NULL UNIQUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE portal_post_tags (
  post_id UUID NOT NULL REFERENCES portal_posts(id) ON DELETE CASCADE,
  tag_id UUID NOT NULL REFERENCES portal_tags(id) ON DELETE CASCADE,
  PRIMARY KEY (post_id, tag_id)
);

CREATE INDEX portal_post_tags_tag_id_idx ON portal_post_tags (tag_id);

CREATE TABLE portal_gallery_albums (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  title VARCHAR(200) NOT NULL,
  slug VARCHAR(220) NOT NULL UNIQUE,
  description TEXT NULL,
  event_date DATE NOT NULL,
  cover_file_id UUID NULL REFERENCES files(id) ON DELETE SET NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SCHEDULED', 'PUBLISHED', 'ARCHIVED')),
  published_at TIMESTAMPTZ NULL,
  scheduled_at TIMESTAMPTZ NULL,
  author_id UUID NOT NULL,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX portal_gallery_albums_status_published_at_idx
  ON portal_gallery_albums (status, published_at);
CREATE INDEX portal_gallery_albums_status_event_date_idx
  ON portal_gallery_albums (status, event_date);
CREATE INDEX portal_gallery_albums_deleted_at_idx
  ON portal_gallery_albums (deleted_at);

CREATE TABLE portal_gallery_photos (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  album_id UUID NOT NULL REFERENCES portal_gallery_albums(id) ON DELETE CASCADE,
  file_id UUID NOT NULL REFERENCES files(id) ON DELETE RESTRICT,
  caption VARCHAR(300) NULL,
  alt_text VARCHAR(300) NOT NULL,
  display_order INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX portal_gallery_photos_album_order_idx
  ON portal_gallery_photos (album_id, display_order);

CREATE TABLE portal_agenda_entries (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  title VARCHAR(200) NOT NULL,
  slug VARCHAR(220) NOT NULL UNIQUE,
  description TEXT NOT NULL,
  start_time TIMESTAMPTZ NOT NULL,
  end_time TIMESTAMPTZ NOT NULL,
  location VARCHAR(200) NOT NULL,
  cover_file_id UUID NULL REFERENCES files(id) ON DELETE SET NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SCHEDULED', 'PUBLISHED', 'ARCHIVED')),
  published_at TIMESTAMPTZ NULL,
  scheduled_at TIMESTAMPTZ NULL,
  author_id UUID NOT NULL,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ NULL,
  CHECK (end_time > start_time)
);

CREATE INDEX portal_agenda_entries_status_start_time_idx
  ON portal_agenda_entries (status, start_time);
CREATE INDEX portal_agenda_entries_status_end_time_idx
  ON portal_agenda_entries (status, end_time);
CREATE INDEX portal_agenda_entries_deleted_at_idx
  ON portal_agenda_entries (deleted_at);

CREATE TABLE portal_pages (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  title VARCHAR(200) NOT NULL,
  slug VARCHAR(220) NOT NULL UNIQUE,
  body TEXT NOT NULL,
  meta_title VARCHAR(200) NULL,
  meta_description VARCHAR(300) NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SCHEDULED', 'PUBLISHED', 'ARCHIVED')),
  published_at TIMESTAMPTZ NULL,
  author_id UUID NOT NULL,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX portal_pages_status_published_at_idx
  ON portal_pages (status, published_at);
CREATE INDEX portal_pages_deleted_at_idx ON portal_pages (deleted_at);

CREATE TABLE portal_page_slug_history (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  page_id UUID NOT NULL REFERENCES portal_pages(id) ON DELETE CASCADE,
  slug VARCHAR(220) NOT NULL UNIQUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX portal_page_slug_history_page_id_idx
  ON portal_page_slug_history (page_id);

CREATE TABLE portal_nav_items (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  label VARCHAR(60) NOT NULL,
  page_id UUID NULL REFERENCES portal_pages(id) ON DELETE CASCADE,
  route_key VARCHAR(60) NULL,
  external_url VARCHAR(500) NULL,
  display_order INTEGER NOT NULL DEFAULT 0,
  is_active BOOLEAN NOT NULL DEFAULT TRUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CHECK (
    (CASE WHEN page_id IS NOT NULL THEN 1 ELSE 0 END) +
    (CASE WHEN route_key IS NOT NULL THEN 1 ELSE 0 END) +
    (CASE WHEN external_url IS NOT NULL THEN 1 ELSE 0 END) = 1
  )
);

CREATE INDEX portal_nav_items_active_order_idx
  ON portal_nav_items (is_active, display_order);

CREATE TABLE portal_school_profiles (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  key VARCHAR(40) NOT NULL UNIQUE,
  published JSONB NULL,
  draft JSONB NULL,
  published_at TIMESTAMPTZ NULL,
  published_by_id UUID NULL,
  draft_updated_at TIMESTAMPTZ NULL,
  draft_updated_by_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE portal_media_usages (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  file_id UUID NOT NULL REFERENCES files(id) ON DELETE RESTRICT,
  kind VARCHAR(20) NOT NULL CHECK (kind IN ('COVER', 'BODY', 'ATTACHMENT', 'ALBUM_PHOTO', 'PROFILE')),
  post_id UUID NULL REFERENCES portal_posts(id) ON DELETE CASCADE,
  agenda_id UUID NULL REFERENCES portal_agenda_entries(id) ON DELETE CASCADE,
  album_id UUID NULL REFERENCES portal_gallery_albums(id) ON DELETE CASCADE,
  page_id UUID NULL REFERENCES portal_pages(id) ON DELETE CASCADE,
  profile_id UUID NULL REFERENCES portal_school_profiles(id) ON DELETE CASCADE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  CHECK (
    (CASE WHEN post_id IS NOT NULL THEN 1 ELSE 0 END) +
    (CASE WHEN agenda_id IS NOT NULL THEN 1 ELSE 0 END) +
    (CASE WHEN album_id IS NOT NULL THEN 1 ELSE 0 END) +
    (CASE WHEN page_id IS NOT NULL THEN 1 ELSE 0 END) +
    (CASE WHEN profile_id IS NOT NULL THEN 1 ELSE 0 END) = 1
  )
);

CREATE INDEX portal_media_usages_file_id_idx ON portal_media_usages (file_id);
CREATE INDEX portal_media_usages_post_id_idx ON portal_media_usages (post_id);
CREATE INDEX portal_media_usages_agenda_id_idx ON portal_media_usages (agenda_id);
CREATE INDEX portal_media_usages_album_id_idx ON portal_media_usages (album_id);
CREATE INDEX portal_media_usages_page_id_idx ON portal_media_usages (page_id);
CREATE INDEX portal_media_usages_profile_id_idx ON portal_media_usages (profile_id);

CREATE TABLE portal_homepage_sections (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  key VARCHAR(40) NOT NULL UNIQUE,
  item_count INTEGER NOT NULL DEFAULT 3 CHECK (item_count BETWEEN 1 AND 12),
  is_enabled BOOLEAN NOT NULL DEFAULT TRUE,
  display_order INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO portal_post_categories (name, slug, display_order)
VALUES
  ('Kegiatan', 'kegiatan', 1),
  ('Prestasi', 'prestasi', 2),
  ('Akademik', 'akademik', 3),
  ('Kesantrian', 'kesantrian', 4)
ON CONFLICT (slug) WHERE deleted_at IS NULL DO NOTHING;

INSERT INTO portal_homepage_sections (key, item_count, display_order)
VALUES
  ('berita', 3, 1),
  ('pengumuman', 3, 2),
  ('agenda', 3, 3),
  ('galeri', 6, 4)
ON CONFLICT (key) DO NOTHING;

INSERT INTO portal_nav_items (label, route_key, display_order)
SELECT v.label, v.route_key, v.display_order
FROM (
  VALUES
    ('Berita', 'berita', 1),
    ('Artikel', 'artikel', 2),
    ('Pengumuman', 'pengumuman', 3),
    ('Agenda', 'agenda', 4),
    ('Galeri', 'galeri', 5)
) AS v(label, route_key, display_order)
WHERE NOT EXISTS (SELECT 1 FROM portal_nav_items);
