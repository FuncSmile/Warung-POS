# Changelog

## [1.1.0] — 2026-12-25
- Menambahkan dukungan **Fonnte WhatsApp Gateway** sebagai provider default (`FONNTE`) di samping `META_CLOUD_API` melalui `RoutingWhatsAppProvider` + migrasi `0005_whatsapp_provider_fonnte.sql`.
- Menambahkan webhook status Fonnte `POST /api/v1/webhooks/fonnte` dengan verifikasi token, deduplikasi event, dan update status monotonik (`AUTO_SENT` → `DELIVERED` → `READ` / `FAILED`).
- Menyesuaikan layar `Integrasi WhatsApp` di Flutter agar owner dapat memilih Fonnte/Meta Cloud API dan cukup mengisi Device Token untuk Fonnte.

## [1.0.0] — 2026-12-25
Implementasi penuh WarungPOS MVP (Phase 1 – Phase 9) sesuai PRD & TechSpec v1.0.0:
- **Backend (Rust/Axum/SQLx/PostgreSQL)**:
  - 4 migrasi SQLx lengkap (`users`, `shops`, `refresh_tokens`, `audit_logs`, `categories`, `products`, `customers`, `transactions`, `transaction_items`, `transaction_payments`, `transaction_payment_adjustments`, `idempotency_keys`, `whatsapp_settings`, `reminder_settings`, `reminder_jobs`, `reminder_job_transactions`, `reminder_job_attempts`, `whatsapp_message_logs`, `whatsapp_message_events`, `outbox_events`).
  - Modul Auth (Argon2id, JWT access/refresh rotation, logout revocation, profil & password).
  - Modul Products (kategori, upload gambar opsional, safe archive) & Customers (E.164, opt-in/opt-out).
  - Modul POS/Transactions (kalkulasi backend, snapshot item, `Idempotency-Key`, void + `VOID_REFUND` adjustment).
  - Modul Payments & Debts (pembayaran sebagian/lunas atomic, agregasi utang, cancel reminder otomatis saat lunas).
  - Modul Dashboard & Reports (`Asia/Jakarta`, pemisahan penjualan vs kas diterima vs utang baru vs bayar utang).
  - Modul WhatsApp (AES-256-GCM token encryption, Cloud API provider + mock, webhook GET verify & HMAC-SHA256 + deduplikasi, outbox worker).
  - Modul Smart Reminders (`MANUAL_ONLY`, `AUTOMATIC_ONLY`, `MANUAL_WITH_AUTO_FALLBACK`, atomic `FOR UPDATE SKIP LOCKED`, 409 Conflict race protection, exponential backoff retry, stuck job recovery).
  - OpenAPI/Swagger UI & health check.
- **Mobile (Flutter Android MVP)**:
  - Arsitektur feature-first dengan Riverpod, Dio (single-flight refresh token interceptor), GoRouter (5-tab bottom navigation), Material 3, Secure Storage, `fl_chart`, `url_launcher`, `image_picker`.
  - Seluruh layar MVP: Login, Register, Dashboard, POS, Utang, Detail Utang & Pembayaran, Riwayat, Detail Transaksi & Void, Produk & Form, Pelanggan & Form, Laporan, Reminder & Pengaturan Reminder, Integrasi WhatsApp & Riwayat Pesan, Pengaturan & Profil.
- **Infrastructure & Docs**:
  - Multi-stage `backend/Dockerfile`, `infra/docker-compose.yml`, `infra/docker-compose.dev.yml`, konfigurasi Nginx HTTPS/TLS, skrip backup/restore PostgreSQL, dan 11 dokumen di `docs/`.
