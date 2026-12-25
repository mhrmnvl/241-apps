CREATE INDEX portal_agenda_entries_cover_file_id_idx ON portal_agenda_entries (cover_file_id);
CREATE INDEX portal_gallery_albums_cover_file_id_idx ON portal_gallery_albums (cover_file_id);
CREATE INDEX portal_gallery_photos_file_id_idx ON portal_gallery_photos (file_id);
CREATE INDEX portal_nav_items_page_id_idx ON portal_nav_items (page_id);
CREATE INDEX portal_posts_cover_file_id_idx ON portal_posts (cover_file_id);
CREATE INDEX portal_posts_category_id_idx ON portal_posts (category_id);
CREATE INDEX portal_posts_attachment_file_id_idx ON portal_posts (attachment_file_id);
