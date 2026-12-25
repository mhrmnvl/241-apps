CREATE INDEX daily_presences_work_pattern_id_idx ON daily_presences (work_pattern_id);
CREATE INDEX daily_presences_leave_request_id_idx ON daily_presences (leave_request_id);
CREATE INDEX leave_balances_leave_type_id_idx ON leave_balances (leave_type_id);
CREATE INDEX presence_credentials_replaced_by_id_idx ON presence_credentials (replaced_by_id);
