UPDATE public.inventory_assets a SET next_unit_seq = u.last
FROM (
  SELECT asset_id, max(substring(unit_number FROM '-([0-9]{1,9})$')::integer) AS last
  FROM nest.inventory_asset_units GROUP BY asset_id
) u
WHERE u.asset_id = a.id AND u.last IS NOT NULL;

INSERT INTO public.inventory_loan_counters (loan_date, last_seq)
SELECT day, max(substring(loan_number FROM '-([0-9]{1,9})$')::integer)
FROM nest.inventory_loans, (SELECT (now() AT TIME ZONE 'Asia/Jakarta')::date AS day) today
WHERE loan_number ~ ('^LN-' || to_char(day, 'YYYYMMDD') || '-[0-9]{1,9}$')
GROUP BY day;
