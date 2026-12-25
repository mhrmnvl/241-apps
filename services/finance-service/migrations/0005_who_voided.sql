DO $$
DECLARE
    voidable record;
BEGIN
    FOR voidable IN
        SELECT * FROM (VALUES
            ('cash_transactions', 'journal_entry_id'),
            ('cash_transfers', 'journal_entry_id'),
            ('fund_transfers', 'journal_entry_id'),
            ('student_bills', 'issue_journal_entry_id'),
            ('student_payments', 'journal_entry_id'),
            ('student_savings_transactions', 'journal_entry_id')
        ) AS t (name, journal)
    LOOP
        EXECUTE format('ALTER TABLE %I ADD COLUMN voided_by_id uuid, ADD COLUMN voided_at timestamptz', voidable.name);
        EXECUTE format('ALTER TABLE %I DISABLE TRIGGER set_updated_at', voidable.name);
        EXECUTE format(
            'UPDATE %I t SET voided_by_id = reversal.created_by_id, voided_at = reversal.created_at
             FROM journal_entries original
             JOIN journal_entries reversal ON reversal.id = original.reversed_by_entry_id
             WHERE t.status = ''VOIDED'' AND original.id = t.%I',
            voidable.name, voidable.journal
        );
        EXECUTE format('ALTER TABLE %I ENABLE TRIGGER set_updated_at', voidable.name);
    END LOOP;
END
$$;
