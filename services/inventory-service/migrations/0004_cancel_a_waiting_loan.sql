ALTER TABLE inventory_statuses DROP CONSTRAINT inventory_statuses_system_key_check;
ALTER TABLE inventory_statuses ADD CONSTRAINT inventory_statuses_system_key_check CHECK (
  system_key IS NULL
  OR system_key IN (
    'AVAILABLE',
    'LOAN_PENDING',
    'LOAN_APPROVED',
    'LOANED',
    'LOAN_RETURNED',
    'LOAN_REJECTED',
    'LOAN_CANCELLED'
  )
);

INSERT INTO inventory_statuses (id, code, name, allow_transactions, system_key) VALUES
  ('10000000-0000-0000-0000-000000000007', 'LOAN_CANCELLED', 'Dibatalkan', false, 'LOAN_CANCELLED');

UPDATE inventory_statuses s SET name = labels.new_name
FROM (VALUES
  ('AVAILABLE', 'Available', 'Tersedia'),
  ('LOAN_PENDING', 'Loan Pending', 'Menunggu Persetujuan'),
  ('LOAN_APPROVED', 'Loan Approved', 'Disetujui'),
  ('LOANED', 'Loaned', 'Dipinjam'),
  ('LOAN_RETURNED', 'Loan Returned', 'Dikembalikan'),
  ('LOAN_REJECTED', 'Loan Rejected', 'Ditolak')
) AS labels (system_key, old_name, new_name)
WHERE s.system_key = labels.system_key AND s.name = labels.old_name;

UPDATE inventory_transaction_types t SET name = labels.new_name
FROM (VALUES
  ('TX-LOAN-OUT', 'Loan Out', 'Peminjaman'),
  ('TX-LOAN-IN', 'Loan In', 'Pengembalian'),
  ('TX-LOAN-CANCEL', 'Loan Cancelled', 'Pembatalan Pinjaman')
) AS labels (code, old_name, new_name)
WHERE t.code = labels.code AND t.name = labels.old_name;
