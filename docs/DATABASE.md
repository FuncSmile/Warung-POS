# WarungPOS — Database Schema

Seluruh tabel menggunakan `UUID` sebagai primary key, `TIMESTAMPTZ` dalam UTC untuk timestamp, `BIGINT` untuk nominal Rupiah (tanpa floating point), dan isolasi tenant via `user_id`.

## Migrations (`backend/migrations/`)
1. `0001_init_auth.sql` — `users`, `shops`, `refresh_tokens`, `audit_logs`.
2. `0002_products_customers.sql` — `categories`, `products`, `customers`.
3. `0003_transactions_payments.sql` — `transactions`, `transaction_items`, `transaction_payments`, `transaction_payment_adjustments`, `idempotency_keys`.
4. `0004_whatsapp_reminders_outbox.sql` — `whatsapp_settings`, `reminder_settings`, `reminder_jobs`, `reminder_job_transactions`, `reminder_job_attempts`, `whatsapp_message_logs`, `whatsapp_message_events`, `outbox_events`.

## Aturan Integritas Penting
- `remaining_debt` selalu dihitung dari `transactions.total_amount - SUM(transaction_payments.amount)` untuk transaksi `ACTIVE`.
- `transaction_items` menyimpan snapshot `product_name` dan `unit_price`.
- `transaction_payments` immutable (`amount > 0`); void transaksi berpembayaran mencatat `transaction_payment_adjustments` (`VOID_REFUND`).
- `reminder_jobs` menggunakan index `(status, scheduled_at)` dan `(status, next_retry_at)` untuk claiming efisien via `FOR UPDATE SKIP LOCKED`.
- `whatsapp_message_events.event_dedup_key` memiliki `UNIQUE` constraint untuk deduplikasi webhook idempotent.
