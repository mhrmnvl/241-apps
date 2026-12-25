CREATE INDEX admission_achievements_file_id_idx ON admission_achievements (file_id);
CREATE INDEX admission_announcements_wave_id_idx ON admission_announcements (wave_id);
CREATE INDEX admission_documents_file_id_idx ON admission_documents (file_id);
CREATE INDEX admission_documents_document_type_id_idx ON admission_documents (document_type_id);
CREATE INDEX admission_payments_proof_file_id_idx ON admission_payments (proof_file_id);
CREATE INDEX admission_payments_bank_account_id_idx ON admission_payments (bank_account_id);
CREATE INDEX admission_scholarships_file_id_idx ON admission_scholarships (file_id);
