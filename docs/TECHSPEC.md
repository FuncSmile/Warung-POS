# WarungPOS — Technical Specification Summary

## Stack Aktual yang Diimplementasikan
- **Backend (`backend/`)**: Rust (`edition = 2021`), Axum `0.7`, Tokio, SQLx `0.8` (runtime queries parameterized), PostgreSQL 16, Serde, Argon2id (`argon2`), JWT (`jsonwebtoken`), AES-256-GCM (`aes-gcm`), HMAC-SHA256 (`hmac`/`sha2`), `governor` rate limiting, `utoipa` + Swagger UI, `tracing`.
- **Binaries**: `warungpos-api` (REST API) dan `warungpos-worker` (background scheduler, outbox & reminder processor, stuck job recovery).
- **Mobile (`mobile/`)**: Flutter (Android MVP), Dart, Riverpod (`flutter_riverpod`), Dio (refresh token interceptor single-flight), GoRouter, `flutter_secure_storage`, `fl_chart`, `url_launcher`, `image_picker`, `uuid`.
- **Infrastructure (`infra/`)**: Docker, Docker Compose, Nginx `1.27-alpine` (HTTPS TLS 1.2/1.3), PostgreSQL `16-alpine`, skrip backup/restore.

## Keputusan Resolusi Spesifikasi (Rule 1)
1. **Default Reminder Settings**: DB menggunakan default aman `MANUAL_ONLY` (`is_enabled = false`, `fallback_enabled = false`, `fallback_delay_minutes = 60`). UI merekomendasikan `MANUAL_WITH_AUTO_FALLBACK` setelah Cloud API terkonfigurasi.
2. **Idempotency Transaksi**: Tabel `idempotency_keys` (`UNIQUE(user_id, endpoint, idempotency_key)`) menyimpan hash payload + response untuk mencegah duplikasi dan mendeteksi konflik payload (`409 Conflict`).
3. **Rekonsiliasi Void Transaksi**: `transaction_payments` bersifat immutable; pembatalan transaksi berpembayaran mencatat `transaction_payment_adjustments` (`VOID_REFUND`).
4. **Attempt Retry & Audit Trail**: Tabel `reminder_job_attempts` dan `audit_logs` ditambahkan untuk auditability retry dan tindakan sensitif.
5. **Upload Gambar Produk**: Endpoint terautentikasi `POST /api/v1/uploads/products` menyimpan file JPG/PNG/WEBP (maks 5MB) di volume lokal `UPLOAD_DIR`.
6. **Meta Graph API Version**: Dikonfigurasi via env `WHATSAPP_API_VERSION` (default `v22.0`).
