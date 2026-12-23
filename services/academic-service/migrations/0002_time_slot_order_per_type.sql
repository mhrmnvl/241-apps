DROP INDEX time_slots_order_active_key;

CREATE UNIQUE INDEX time_slots_type_order_active_key
    ON time_slots (type_id, "order")
    WHERE deleted_at IS NULL;
