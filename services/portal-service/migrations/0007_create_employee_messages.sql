CREATE TABLE portal_employee_messages (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  employee_id UUID NOT NULL,
  message VARCHAR(200) NOT NULL,
  status VARCHAR(20) NOT NULL DEFAULT 'DRAFT' CHECK (status IN ('DRAFT', 'SCHEDULED', 'PUBLISHED', 'ARCHIVED')),
  published_at TIMESTAMPTZ NULL,
  scheduled_at TIMESTAMPTZ NULL,
  created_by_id UUID NOT NULL,
  version INTEGER NOT NULL DEFAULT 0,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  deleted_at TIMESTAMPTZ NULL
);

CREATE UNIQUE INDEX portal_employee_messages_employee_id_active_key
  ON portal_employee_messages (employee_id)
  WHERE deleted_at IS NULL;
CREATE INDEX portal_employee_messages_created_at_idx
  ON portal_employee_messages (created_at DESC, id);

CREATE TRIGGER set_updated_at BEFORE UPDATE ON portal_employee_messages FOR EACH ROW
  WHEN (NEW.updated_at IS NOT DISTINCT FROM OLD.updated_at)
  EXECUTE FUNCTION set_updated_at();
