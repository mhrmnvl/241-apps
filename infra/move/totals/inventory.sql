SELECT 'assets' || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*)::text FROM inventory_assets GROUP BY 1
UNION ALL
SELECT 'assets, price', coalesce(sum(purchase_price), 0)::numeric(20,2)::text FROM inventory_assets
UNION ALL
SELECT 'units' || CASE WHEN deleted_at IS NULL THEN '' ELSE ', deleted' END, count(*)::text FROM inventory_asset_units GROUP BY 1
UNION ALL
SELECT 'units, book value', coalesce(sum(current_book_value), 0)::numeric(20,2)::text FROM inventory_asset_units
UNION ALL
SELECT 'loans ' || s.code, count(*)::text FROM inventory_loans l JOIN inventory_statuses s ON s.id = l.status_id GROUP BY 1
ORDER BY 1;
