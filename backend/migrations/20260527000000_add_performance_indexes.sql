-- Composite Index on sales for date range retrieval
CREATE INDEX IF NOT EXISTS idx_sales_store_created_at 
ON sales(store_id, created_at DESC);

-- Composite Index on sale_items for top-selling calculations
CREATE INDEX IF NOT EXISTS idx_sale_items_store_created_at 
ON sale_items(store_id, created_at);

-- Composite Index on expenses for operating expense aggregations
CREATE INDEX IF NOT EXISTS idx_expenses_store_date 
ON expenses(store_id, expense_date);
