ALTER TABLE rapor_format_settings RENAME TO report_card_format_settings;
ALTER INDEX rapor_format_settings_pkey RENAME TO report_card_format_settings_pkey;
ALTER TABLE rdm_settings RENAME COLUMN sumatif_types TO summative_types;
ALTER TABLE rdm_settings RENAME CONSTRAINT rdm_settings_sumatif_types_check TO rdm_settings_summative_types_check;
ALTER TABLE report_cards RENAME COLUMN rapor_snapshot TO print_snapshot;

ALTER TABLE report_cards DISABLE TRIGGER USER;
UPDATE report_cards
SET print_snapshot = (print_snapshot - 'rekap') || jsonb_build_object(
    'recap',
    replace(replace((print_snapshot -> 'rekap')::text, '-ganjil":', '-odd":'), '-genap":', '-even":')::jsonb
)
WHERE print_snapshot ? 'rekap';
ALTER TABLE report_cards ENABLE TRIGGER USER;
