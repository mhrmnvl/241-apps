ALTER TABLE outgoing_letters DROP CONSTRAINT outgoing_letters_status_check;
UPDATE outgoing_letters SET status = 'VOIDED' WHERE status = 'VOID';
ALTER TABLE outgoing_letters ADD CONSTRAINT outgoing_letters_status_check
  CHECK (status IN ('DRAFT', 'RESERVED', 'ISSUED', 'VOIDED'));

ALTER TABLE letter_dispositions DROP CONSTRAINT letter_dispositions_status_check;
UPDATE letter_dispositions SET status = 'COMPLETED' WHERE status = 'DONE';
ALTER TABLE letter_dispositions ADD CONSTRAINT letter_dispositions_status_check
  CHECK (status IN ('PENDING', 'IN_PROGRESS', 'COMPLETED'));
