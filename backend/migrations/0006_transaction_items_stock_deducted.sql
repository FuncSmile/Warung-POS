ALTER TABLE transaction_items
    ADD COLUMN IF NOT EXISTS stock_deducted BOOLEAN NOT NULL DEFAULT FALSE;

UPDATE transaction_items ti
SET stock_deducted = TRUE
FROM products p
WHERE ti.product_id = p.id
  AND p.stock IS NOT NULL
  AND ti.stock_deducted = FALSE;
