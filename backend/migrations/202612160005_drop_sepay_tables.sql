-- Remove unused SePay / payment checkout tables
DROP TABLE IF EXISTS sepay_webhook_logs;
DROP TABLE IF EXISTS payment_checkouts;
DROP TABLE IF EXISTS tenant_payment_configs;
