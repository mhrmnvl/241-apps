CREATE TABLE correspondence_settings (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  key VARCHAR(40) NOT NULL UNIQUE DEFAULT 'default',
  institution_code VARCHAR(40) NOT NULL DEFAULT 'PPI-MTs',
  default_city VARCHAR(80) NOT NULL DEFAULT 'Bandung',
  arabic_institution_name VARCHAR(200) NOT NULL,
  institution_title VARCHAR(200) NOT NULL,
  address_lines TEXT NOT NULL,
  phone VARCHAR(40) NULL,
  email VARCHAR(150) NULL,
  accreditation_bar VARCHAR(255) NULL,
  logo_storage_key VARCHAR(500) NULL,
  stamp_storage_key VARCHAR(500) NULL,
  basmalah_storage_key VARCHAR(500) NULL,
  closing_motto_arabic TEXT NOT NULL,
  default_number_pattern VARCHAR(120) NOT NULL DEFAULT '{seq}/{inst}/{code}/{romanMonth}/{year}',
  updated_by_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE correspondence_signers (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  employee_id UUID NULL,
  user_id UUID NULL,
  name VARCHAR(150) NOT NULL,
  title VARCHAR(150) NOT NULL,
  nip VARCHAR(50) NULL,
  signature_storage_key VARCHAR(500) NULL,
  is_default BOOLEAN NOT NULL DEFAULT false,
  is_active BOOLEAN NOT NULL DEFAULT true,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX correspondence_signers_single_default_key
  ON correspondence_signers (is_default)
  WHERE is_default = true AND deleted_at IS NULL;

CREATE INDEX correspondence_signers_active_default_idx
  ON correspondence_signers (is_active, is_default);

CREATE TABLE letter_categories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  name VARCHAR(100) NOT NULL,
  code VARCHAR(30) NOT NULL,
  default_layout VARCHAR(20) NOT NULL DEFAULT 'FORMAL_LETTER' CHECK (default_layout IN ('FORMAL_LETTER', 'DECREE')),
  number_pattern VARCHAR(120) NULL,
  sequence_padding INTEGER NOT NULL DEFAULT 3 CHECK (sequence_padding BETWEEN 1 AND 8),
  description VARCHAR(300) NULL,
  is_active BOOLEAN NOT NULL DEFAULT true,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX letter_categories_code_active_key
  ON letter_categories (code)
  WHERE deleted_at IS NULL;

CREATE INDEX letter_categories_active_sort_idx
  ON letter_categories (is_active, sort_order);

CREATE TABLE letter_sequence_counters (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  category_id UUID NOT NULL REFERENCES letter_categories(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  year INTEGER NOT NULL CHECK (year BETWEEN 2000 AND 2100),
  last_number INTEGER NOT NULL DEFAULT 0 CHECK (last_number >= 0),
  CONSTRAINT letter_sequence_counters_category_year_key UNIQUE (category_id, year)
);

CREATE TABLE letter_templates (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  category_id UUID NOT NULL REFERENCES letter_categories(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  name VARCHAR(150) NOT NULL,
  layout_type VARCHAR(20) NOT NULL CHECK (layout_type IN ('FORMAL_LETTER', 'DECREE')),
  entity_source VARCHAR(20) NOT NULL DEFAULT 'NONE' CHECK (entity_source IN ('NONE', 'STUDENT', 'EMPLOYEE', 'EMPLOYEES_MULTI')),
  default_subject VARCHAR(255) NOT NULL,
  default_attachment_label VARCHAR(100) NOT NULL DEFAULT '-',
  show_recipient_block BOOLEAN NOT NULL DEFAULT true,
  default_recipient_html TEXT NULL,
  show_basmalah BOOLEAN NOT NULL DEFAULT false,
  show_hijri_date BOOLEAN NOT NULL DEFAULT true,
  show_closing_motto BOOLEAN NOT NULL DEFAULT true,
  body_html TEXT NOT NULL,
  decree_sections JSONB NULL,
  has_appendix BOOLEAN NOT NULL DEFAULT false,
  appendix_title VARCHAR(255) NULL,
  appendix_html TEXT NULL,
  is_active BOOLEAN NOT NULL DEFAULT true,
  created_by_id UUID NULL,
  updated_by_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX letter_templates_category_active_idx
  ON letter_templates (category_id, is_active);

CREATE TABLE outgoing_letters (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  category_id UUID NOT NULL REFERENCES letter_categories(id) ON DELETE RESTRICT ON UPDATE CASCADE,
  template_id UUID NULL REFERENCES letter_templates(id) ON DELETE SET NULL ON UPDATE CASCADE,
  mode VARCHAR(20) NOT NULL CHECK (mode IN ('COMPOSED', 'EXTERNAL_UPLOAD', 'RESERVED_ONLY')),
  status VARCHAR(20) NOT NULL CHECK (status IN ('DRAFT', 'RESERVED', 'ISSUED', 'VOID')),
  layout_type VARCHAR(20) NOT NULL CHECK (layout_type IN ('FORMAL_LETTER', 'DECREE')),
  letter_year INTEGER NOT NULL,
  sequence_number INTEGER NULL,
  letter_number VARCHAR(120) NULL UNIQUE,
  letter_date DATE NOT NULL,
  hijri_date_text VARCHAR(80) NULL,
  city VARCHAR(80) NOT NULL,
  subject VARCHAR(300) NOT NULL,
  recipient_summary VARCHAR(255) NULL,
  attachment_label VARCHAR(100) NOT NULL DEFAULT '-',
  show_recipient_block BOOLEAN NOT NULL DEFAULT true,
  recipient_html TEXT NULL,
  show_basmalah BOOLEAN NOT NULL DEFAULT false,
  show_hijri_date BOOLEAN NOT NULL DEFAULT true,
  show_closing_motto BOOLEAN NOT NULL DEFAULT true,
  body_html TEXT NULL,
  decree_sections JSONB NULL,
  has_appendix BOOLEAN NOT NULL DEFAULT false,
  appendix_title VARCHAR(255) NULL,
  appendix_html TEXT NULL,
  signer_id UUID NULL REFERENCES correspondence_signers(id) ON DELETE SET NULL ON UPDATE CASCADE,
  use_digital_signature BOOLEAN NOT NULL DEFAULT false,
  use_digital_stamp BOOLEAN NOT NULL DEFAULT false,
  subject_entity_type VARCHAR(20) NULL,
  subject_entity_id UUID NULL,
  letterhead_snapshot JSONB NULL,
  signer_snapshot JSONB NULL,
  archive_file_storage_key VARCHAR(500) NULL,
  archive_file_original_name VARCHAR(255) NULL,
  archive_file_mime_type VARCHAR(100) NULL,
  archive_file_size_bytes INTEGER NULL,
  issued_at TIMESTAMPTZ NULL,
  issued_by_id UUID NULL,
  voided_at TIMESTAMPTZ NULL,
  voided_by_id UUID NULL,
  void_reason VARCHAR(300) NULL,
  notes TEXT NULL,
  created_by_id UUID NOT NULL,
  updated_by_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX outgoing_letters_category_year_seq_key
  ON outgoing_letters (category_id, letter_year, sequence_number)
  WHERE sequence_number IS NOT NULL;

CREATE INDEX outgoing_letters_year_category_status_idx
  ON outgoing_letters (letter_year, category_id, status);

CREATE INDEX outgoing_letters_letter_date_idx
  ON outgoing_letters (letter_date);

CREATE INDEX outgoing_letters_status_idx
  ON outgoing_letters (status);

CREATE TABLE incoming_agenda_counters (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  year INTEGER NOT NULL UNIQUE CHECK (year BETWEEN 2000 AND 2100),
  last_number INTEGER NOT NULL DEFAULT 0 CHECK (last_number >= 0)
);

CREATE TABLE incoming_letters (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  agenda_year INTEGER NOT NULL,
  agenda_number INTEGER NOT NULL,
  origin_letter_number VARCHAR(150) NOT NULL,
  letter_date DATE NOT NULL,
  received_date DATE NOT NULL,
  sender_name VARCHAR(200) NOT NULL,
  subject VARCHAR(300) NOT NULL,
  urgency VARCHAR(20) NOT NULL DEFAULT 'NORMAL' CHECK (urgency IN ('NORMAL', 'IMPORTANT', 'URGENT')),
  summary TEXT NULL,
  file_storage_key VARCHAR(500) NULL,
  file_original_name VARCHAR(255) NULL,
  file_mime_type VARCHAR(100) NULL,
  file_size_bytes INTEGER NULL,
  created_by_id UUID NOT NULL,
  updated_by_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL,
  CONSTRAINT incoming_letters_agenda_year_number_key UNIQUE (agenda_year, agenda_number)
);

CREATE INDEX incoming_letters_year_received_date_idx
  ON incoming_letters (agenda_year, received_date);

CREATE INDEX incoming_letters_urgency_idx
  ON incoming_letters (urgency);

CREATE TABLE letter_dispositions (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  incoming_letter_id UUID NOT NULL REFERENCES incoming_letters(id) ON DELETE CASCADE ON UPDATE CASCADE,
  assignee_user_id UUID NOT NULL,
  assignee_name_snapshot VARCHAR(150) NOT NULL,
  assignee_position_snapshot VARCHAR(150) NULL,
  instruction TEXT NOT NULL,
  due_date DATE NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'PENDING' CHECK (status IN ('PENDING', 'IN_PROGRESS', 'DONE')),
  completion_note TEXT NULL,
  assigned_by_id UUID NOT NULL,
  updated_by_id UUID NULL,
  completed_at TIMESTAMPTZ NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE INDEX letter_dispositions_incoming_letter_idx
  ON letter_dispositions (incoming_letter_id);

CREATE INDEX letter_dispositions_assignee_status_idx
  ON letter_dispositions (assignee_user_id, status);

INSERT INTO correspondence_settings (
  key,
  institution_code,
  default_city,
  arabic_institution_name,
  institution_title,
  address_lines,
  phone,
  email,
  accreditation_bar,
  closing_motto_arabic,
  default_number_pattern
) VALUES (
  'default',
  'PPI-MTs',
  'Bandung',
  'المدرسة الثانوية برساتوان إسلام ٢٤١ الإخلاص',
  'MADRASAH TSANAWIYAH PERSIS 241 AL-IKHLASH',
  'Bandung, Jawa Barat',
  NULL,
  NULL,
  NULL,
  'اللَّهُ يَأْخُذُ بِأَيْدِيْنَا إِلَى مَا فِيْهِ خَيْرٌ لِلْإِسْلاَمِ وَ الْمُسْلِمِيْن',
  '{seq}/{inst}/{code}/{romanMonth}/{year}'
) ON CONFLICT (key) DO NOTHING;

INSERT INTO letter_categories (
  code,
  name,
  default_layout,
  sequence_padding,
  description,
  sort_order
) VALUES
  ('SKep', 'Keputusan', 'DECREE', 3, 'Surat Keputusan Kepala Madrasah dan pembentukan panitia', 1),
  ('SKet', 'Keterangan', 'FORMAL_LETTER', 3, 'Surat keterangan aktif belajar, kelakuan baik, dan lainnya', 2),
  ('SLeg', 'Legalisir', 'FORMAL_LETTER', 3, 'Surat pengantar dan catatan legalisir dokumen', 3),
  ('SPOr', 'Panggilan Orangtua', 'FORMAL_LETTER', 3, 'Surat pemanggilan orangtua atau wali santri', 4),
  ('SPem', 'Pemberitahuan', 'FORMAL_LETTER', 3, 'Surat pemberitahuan resmi kegiatan atau agenda madrasah', 5),
  ('SPer', 'Peringatan', 'FORMAL_LETTER', 3, 'Surat peringatan kedisiplinan atau administrasi', 6),
  ('BOS', 'BOS', 'FORMAL_LETTER', 3, 'Surat menyurat administrasi Bantuan Operasional Sekolah', 7),
  ('SPny', 'Pernyataan', 'FORMAL_LETTER', 3, 'Surat pernyataan lembaga atau pegawai', 8),
  ('SPnS', 'Pernyataan Santri', 'FORMAL_LETTER', 3, 'Surat pernyataan terkait santri', 9),
  ('SPrm', 'Permohonan', 'FORMAL_LETTER', 3, 'Surat permohonan izin, bantuan, atau rekomendasi', 10),
  ('STug', 'Tugas', 'FORMAL_LETTER', 3, 'Surat perintah tugas pegawai atau pendidik', 11),
  ('SUnd', 'Undangan', 'FORMAL_LETTER', 3, 'Surat undangan rapat atau acara resmi', 12)
ON CONFLICT (code) WHERE deleted_at IS NULL DO NOTHING;

INSERT INTO letter_templates (
  category_id,
  name,
  layout_type,
  entity_source,
  default_subject,
  default_attachment_label,
  show_recipient_block,
  default_recipient_html,
  show_basmalah,
  show_hijri_date,
  show_closing_motto,
  body_html,
  decree_sections,
  has_appendix,
  appendix_title,
  appendix_html
)
SELECT
  c.id,
  'Pemberitahuan Umum',
  'FORMAL_LETTER',
  'NONE',
  'Pemberitahuan Kegiatan Madrasah',
  '-',
  true,
  '<p>Kepada Yth.<br>Bapak/Ibu Orang Tua/Wali Santri<br>di Tempat</p>',
  false,
  true,
  true,
  '<p><em>Assalamu''alaikum warahmatullahi wabarakatuh.</em></p><p>Dengan hormat, sehubungan dengan agenda kegiatan {{nama_sekolah}} pada Tahun Pelajaran {{tahun_ajaran}}, bersama ini kami sampaikan pemberitahuan sebagai berikut:</p><p>Demikian surat pemberitahuan ini kami sampaikan. Atas perhatian dan kerja sama Bapak/Ibu kami ucapkan terima kasih.</p><p><em>Wassalamu''alaikum warahmatullahi wabarakatuh.</em></p>',
  NULL,
  false,
  NULL,
  NULL
FROM letter_categories c
WHERE c.code = 'SPem'
  AND c.deleted_at IS NULL
  AND NOT EXISTS (
    SELECT 1
    FROM letter_templates t
    WHERE t.category_id = c.id
      AND t.name = 'Pemberitahuan Umum'
      AND t.deleted_at IS NULL
  );

INSERT INTO letter_templates (
  category_id,
  name,
  layout_type,
  entity_source,
  default_subject,
  default_attachment_label,
  show_recipient_block,
  default_recipient_html,
  show_basmalah,
  show_hijri_date,
  show_closing_motto,
  body_html,
  decree_sections,
  has_appendix,
  appendix_title,
  appendix_html
)
SELECT
  c.id,
  'Surat Keterangan Aktif Belajar',
  'FORMAL_LETTER',
  'STUDENT',
  'Surat Keterangan Aktif Belajar',
  '-',
  false,
  NULL,
  true,
  true,
  true,
  '<p>Yang bertanda tangan di bawah ini, {{jabatan_penandatangan}} {{nama_sekolah}} ({{alamat_sekolah}}), menerangkan bahwa:</p><table><tbody><tr><td>Nama Lengkap</td><td>: {{nama_siswa}}</td></tr><tr><td>NIS / NISN</td><td>: {{nis}} / {{nisn}}</td></tr><tr><td>Tempat, Tanggal Lahir</td><td>: {{ttl_siswa}}</td></tr><tr><td>Kelas</td><td>: {{kelas_siswa}}</td></tr><tr><td>Jenis Kelamin</td><td>: {{jenis_kelamin_siswa}}</td></tr></tbody></table><p>Adalah benar santri aktif pada {{nama_sekolah}} Tahun Pelajaran {{tahun_ajaran}}. Demikian surat keterangan ini dibuat untuk dipergunakan sebagaimana mestinya.</p>',
  NULL,
  false,
  NULL,
  NULL
FROM letter_categories c
WHERE c.code = 'SKet'
  AND c.deleted_at IS NULL
  AND NOT EXISTS (
    SELECT 1
    FROM letter_templates t
    WHERE t.category_id = c.id
      AND t.name = 'Surat Keterangan Aktif Belajar'
      AND t.deleted_at IS NULL
  );

INSERT INTO letter_templates (
  category_id,
  name,
  layout_type,
  entity_source,
  default_subject,
  default_attachment_label,
  show_recipient_block,
  default_recipient_html,
  show_basmalah,
  show_hijri_date,
  show_closing_motto,
  body_html,
  decree_sections,
  has_appendix,
  appendix_title,
  appendix_html
)
SELECT
  c.id,
  'Surat Perintah Tugas',
  'FORMAL_LETTER',
  'EMPLOYEE',
  'Surat Perintah Tugas',
  '-',
  false,
  NULL,
  false,
  true,
  true,
  '<p>Yang bertanda tangan di bawah ini, {{jabatan_penandatangan}} {{nama_sekolah}}, memberikan tugas kepada:</p><table><tbody><tr><td>Nama</td><td>: {{nama_pegawai}}</td></tr><tr><td>Jabatan</td><td>: {{jabatan_pegawai}}</td></tr><tr><td>NIP</td><td>: {{nip_pegawai}}</td></tr></tbody></table><p>Untuk melaksanakan tugas kedinasan dengan penuh tanggung jawab dan melaporkan hasilnya setelah selesai.</p>',
  NULL,
  false,
  NULL,
  NULL
FROM letter_categories c
WHERE c.code = 'STug'
  AND c.deleted_at IS NULL
  AND NOT EXISTS (
    SELECT 1
    FROM letter_templates t
    WHERE t.category_id = c.id
      AND t.name = 'Surat Perintah Tugas'
      AND t.deleted_at IS NULL
  );

INSERT INTO letter_templates (
  category_id,
  name,
  layout_type,
  entity_source,
  default_subject,
  default_attachment_label,
  show_recipient_block,
  default_recipient_html,
  show_basmalah,
  show_hijri_date,
  show_closing_motto,
  body_html,
  decree_sections,
  has_appendix,
  appendix_title,
  appendix_html
)
SELECT
  c.id,
  'SK Pembentukan Panitia / Tim Kerja',
  'DECREE',
  'EMPLOYEES_MULTI',
  'Pembentukan Panitia Kegiatan Madrasah',
  '1 (satu) berkas',
  false,
  NULL,
  true,
  true,
  false,
  '<p></p>',
  '{"headerTitle":"SURAT KEPUTUSAN KEPALA MADRASAH","aboutTitle":"PEMBENTUKAN PANITIA KEGIATAN MADRASAH TAHUN PELAJARAN {{tahun_ajaran}}","considering":["Bahwa dalam rangka kelancaran pelaksanaan kegiatan di {{nama_sekolah}}, dipandang perlu membentuk panitia pelaksana.","Bahwa nama-nama yang tercantum dalam lampiran keputusan ini dipandang cakap dan memenuhi syarat untuk melaksanakan tugas dimaksud."],"recalling":["Undang-Undang Nomor 20 Tahun 2003 tentang Sistem Pendidikan Nasional.","Program Kerja {{nama_sekolah}} Tahun Pelajaran {{tahun_ajaran}}."],"noticing":["Hasil rapat pimpinan dan dewan guru {{nama_sekolah}}."],"decisions":[{"ordinal":"KESATU","content":"Membentuk Panitia Kegiatan sebagaimana tercantum dalam lampiran Surat Keputusan ini."},{"ordinal":"KEDUA","content":"Panitia bertugas merencanakan, melaksanakan, dan melaporkan hasil kegiatan kepada Kepala Madrasah."},{"ordinal":"KETIGA","content":"Keputusan ini berlaku sejak tanggal ditetapkan dan apabila terdapat kekeliruan akan diperbaiki sebagaimana mestinya."}],"copies":["Arsip Tata Usaha {{nama_sekolah}}","Yang bersangkutan untuk dilaksanakan"]}'::jsonb,
  true,
  'SUSUNAN PANITIA KEGIATAN',
  '<p>{{tabel_pegawai}}</p>'
FROM letter_categories c
WHERE c.code = 'SKep'
  AND c.deleted_at IS NULL
  AND NOT EXISTS (
    SELECT 1
    FROM letter_templates t
    WHERE t.category_id = c.id
      AND t.name = 'SK Pembentukan Panitia / Tim Kerja'
      AND t.deleted_at IS NULL
  );
