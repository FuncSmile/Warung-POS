# WarungPOS — Security Specification

## Kontrol Keamanan yang Diimplementasikan
- **Password Hashing**: Argon2id (`argon2` crate) dengan random salt per password; kebijakan minimal 8 karakter kombinasi huruf & angka.
- **Autentikasi JWT**: Access token berumur pendek (default 15 menit) dan refresh token berumur lebih panjang (default 30 hari). Refresh token disimpan sebagai hash SHA-256 di `refresh_tokens`, mendukung **rotasi token** dan **pencabutan saat logout / ubah password**.
- **Tenant Isolation**: Setiap query bisnis membatasi `user_id` yang diekstrak dari JWT claims (`AuthUser`). Request lintas tenant mengembalikan `404 Not Found`.
- **Enkripsi Kredensial WhatsApp**: Access token WhatsApp Business dienkripsi **AES-256-GCM** dengan random 12-byte nonce menggunakan `TOKEN_ENCRYPTION_KEY`. Endpoint `GET /whatsapp/settings` hanya mengembalikan `has_access_token: boolean`. Flutter tidak pernah menyimpan token WhatsApp.
- **Webhook Verification**: `GET /webhooks/whatsapp` memeriksa `hub.verify_token`; `POST /webhooks/whatsapp` memverifikasi header `X-Hub-Signature-256` dengan HMAC-SHA256 constant-time (`WHATSAPP_APP_SECRET`).
- **Rate Limiting**: Middleware `governor` membatasi request pada login, registrasi, ubah password, tes WhatsApp, dan webhook.
- **SQL Injection & Error Handling**: Semua query menggunakan SQLx parameterized queries. Detail internal database dan stack trace tidak pernah dikirim ke client.
- **Audit Trail**: `audit_logs` mencatat registrasi, perubahan profil/password, pelanggan, pembuatan & void transaksi, pembayaran, pembatalan/konfirmasi reminder, dan perubahan konfigurasi WhatsApp (tanpa secret).
- **Transport**: Nginx mengonfigurasi TLS 1.2/1.3, HSTS, `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`. PostgreSQL di production tidak diekspos ke internet.
