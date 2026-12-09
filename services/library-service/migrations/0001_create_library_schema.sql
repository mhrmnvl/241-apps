CREATE TABLE book_categories (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  code VARCHAR(32) NOT NULL,
  name VARCHAR(120) NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX book_categories_active_code_key
  ON book_categories (code)
  WHERE deleted_at IS NULL;

CREATE TABLE book_titles (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  category_id UUID NOT NULL REFERENCES book_categories(id),
  title VARCHAR(255) NOT NULL,
  author VARCHAR(255) NOT NULL,
  publisher VARCHAR(255) NULL,
  publish_year SMALLINT NULL,
  isbn VARCHAR(32) NULL,
  ddc_code VARCHAR(32) NULL,
  shelf_location VARCHAR(64) NULL,
  language VARCHAR(32) NOT NULL DEFAULT 'id',
  description TEXT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX book_titles_active_isbn_key
  ON book_titles (isbn)
  WHERE isbn IS NOT NULL AND deleted_at IS NULL;

CREATE INDEX book_titles_category_idx
  ON book_titles (category_id)
  WHERE deleted_at IS NULL;

CREATE TABLE book_copies (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  title_id UUID NOT NULL REFERENCES book_titles(id),
  copy_code VARCHAR(64) NOT NULL,
  condition VARCHAR(16) NOT NULL CHECK (condition IN ('GOOD', 'DAMAGED', 'LOST')),
  status VARCHAR(16) NOT NULL CHECK (status IN ('AVAILABLE', 'BORROWED', 'MAINTENANCE', 'RETIRED')),
  acquisition_source VARCHAR(16) NOT NULL CHECK (acquisition_source IN ('BOS', 'GRANT', 'PURCHASE', 'OTHER')),
  acquired_at DATE NULL,
  notes TEXT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX book_copies_active_copy_code_key
  ON book_copies (copy_code)
  WHERE deleted_at IS NULL;

CREATE INDEX book_copies_title_status_idx
  ON book_copies (title_id, status)
  WHERE deleted_at IS NULL;

CREATE TABLE library_policies (
  borrower_type VARCHAR(16) PRIMARY KEY CHECK (borrower_type IN ('STUDENT', 'EMPLOYEE')),
  max_active_loans SMALLINT NOT NULL CHECK (max_active_loans >= 1),
  loan_duration_days SMALLINT NOT NULL CHECK (loan_duration_days >= 1),
  max_renewals SMALLINT NOT NULL CHECK (max_renewals >= 0),
  renewal_duration_days SMALLINT NOT NULL CHECK (renewal_duration_days >= 1),
  daily_fine_rupiah BIGINT NOT NULL CHECK (daily_fine_rupiah >= 0),
  block_borrow_on_overdue BOOLEAN NOT NULL DEFAULT true,
  block_borrow_on_unpaid_fine BOOLEAN NOT NULL DEFAULT false,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_by_user_id UUID NULL
);

CREATE TABLE book_loans (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  copy_id UUID NOT NULL REFERENCES book_copies(id),
  borrower_user_id UUID NOT NULL,
  borrower_type VARCHAR(16) NOT NULL CHECK (borrower_type IN ('STUDENT', 'EMPLOYEE')),
  status VARCHAR(16) NOT NULL CHECK (status IN ('ACTIVE', 'RETURNED', 'LOST')),
  borrowed_at TIMESTAMPTZ NOT NULL,
  due_date DATE NOT NULL,
  returned_at TIMESTAMPTZ NULL,
  return_condition VARCHAR(16) NULL CHECK (return_condition IN ('GOOD', 'DAMAGED')),
  renewal_count SMALLINT NOT NULL DEFAULT 0 CHECK (renewal_count >= 0),
  issued_by_user_id UUID NOT NULL,
  returned_by_user_id UUID NULL,
  notes TEXT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX book_loans_one_active_per_copy_key
  ON book_loans (copy_id)
  WHERE status = 'ACTIVE';

CREATE INDEX book_loans_borrower_status_idx
  ON book_loans (borrower_user_id, status);

CREATE INDEX book_loans_active_due_date_idx
  ON book_loans (due_date)
  WHERE status = 'ACTIVE';

CREATE TABLE loan_fines (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  loan_id UUID NOT NULL REFERENCES book_loans(id),
  borrower_user_id UUID NOT NULL,
  reason VARCHAR(16) NOT NULL CHECK (reason IN ('OVERDUE', 'LOST_BOOK', 'DAMAGED_BOOK')),
  overdue_days INTEGER NOT NULL DEFAULT 0 CHECK (overdue_days >= 0),
  amount_rupiah BIGINT NOT NULL CHECK (amount_rupiah > 0),
  status VARCHAR(16) NOT NULL CHECK (status IN ('UNPAID', 'PAID', 'WAIVED')),
  paid_at TIMESTAMPTZ NULL,
  waived_at TIMESTAMPTZ NULL,
  waive_reason TEXT NULL,
  handled_by_user_id UUID NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  CONSTRAINT loan_fines_loan_reason_key UNIQUE (loan_id, reason)
);

CREATE INDEX loan_fines_borrower_status_idx
  ON loan_fines (borrower_user_id, status);

INSERT INTO library_policies (
  borrower_type,
  max_active_loans,
  loan_duration_days,
  max_renewals,
  renewal_duration_days,
  daily_fine_rupiah,
  block_borrow_on_overdue,
  block_borrow_on_unpaid_fine
) VALUES
  ('STUDENT', 3, 7, 1, 7, 500, true, false),
  ('EMPLOYEE', 5, 14, 1, 7, 0, true, false)
ON CONFLICT (borrower_type) DO NOTHING;

INSERT INTO book_categories (code, name) VALUES
  ('000', 'Karya Umum & Komputer'),
  ('100', 'Filsafat & Psikologi'),
  ('200', 'Agama & Keislaman'),
  ('2X1', 'Al-Quran & Tafsir'),
  ('2X2', 'Hadits & Ilmu Hadits'),
  ('2X3', 'Aqidah & Akhlaq'),
  ('2X4', 'Fiqih & Ushul Fiqih'),
  ('300', 'Ilmu Sosial'),
  ('400', 'Bahasa (Arab, Inggris, Indonesia)'),
  ('500', 'Matematika & IPA'),
  ('600', 'Teknologi & Ilmu Terapan'),
  ('700', 'Kesenian & Olahraga'),
  ('800', 'Kesusastraan'),
  ('900', 'Sejarah & Geografi')
ON CONFLICT DO NOTHING;
