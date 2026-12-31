# WarungPOS — REST API Reference

Base URL: `/api/v1` | Dokumentasi interaktif OpenAPI/Swagger UI tersedia di `/swagger-ui` (spec JSON: `/api-docs/openapi.json`).

## Format Respons Standar
- **Success**: `{ "success": true, "message": "...", "data": ..., "meta": null | { page, per_page, total, total_pages } }`
- **Error**: `{ "success": false, "message": "...", "error": { "code": "...", "details": [...] } }`

## Endpoint Utama
- **Health**: `GET /health`
- **App Version (Public)**: `GET /app/version` (info versi APK terbaru, `force_update`, `download_url`, `release_notes`)
- **Auth**: `POST /auth/register`, `POST /auth/login`, `POST /auth/refresh`, `POST /auth/logout`, `GET /auth/me`, `PATCH /auth/me`, `PUT /auth/password`
- **Categories & Products**: `GET/POST /categories`, `PATCH /categories/{id}`, `GET/POST /products`, `GET/PATCH/DELETE /products/{id}` (DELETE = safe archive), `POST /uploads/products`
- **Customers**: `GET/POST /customers`, `GET/PATCH/DELETE /customers/{id}` (DELETE = hapus permanen bila belum dipakai, atau safe archive bila ada riwayat; `409` bila masih ada utang aktif), `GET /customers/{id}/transactions`, `GET /customers/{id}/debts`, `GET /customers/{id}/balance`
- **Transactions**: `GET/POST /transactions` (mendukung header `Idempotency-Key`), `GET /transactions/{id}`, `POST /transactions/{id}/void`
- **Payments**: `GET/POST /transactions/{id}/payments`, `POST /debts/customers/{id}/payments` (cicil/lunasi utang pelanggan; nominal dialokasikan otomatis FIFO ke transaksi utang terlama, mendukung `Idempotency-Key`, `paid_at` = waktu pembayaran), `GET /payments`, `GET /payments/{id}`
- **Debts**: `GET /debts`, `GET /debts/summary`, `GET /debts/customers/{id}` — detail utang menyertakan `transactions[].items` (rincian menu yang dipesan per transaksi) tanpa mengubah perhitungan total/dibayar/sisa. Reminder menghitung Total Harga & Sudah Dibayar dari seluruh transaksi kredit aktif pelanggan (termasuk yang sudah lunas), sedangkan daftar item & tanggal hanya dari transaksi yang masih bersisa.
- **Dashboard & Reports**: `GET /dashboard/summary`, `GET /reports/daily`, `GET /reports/monthly`, `GET /reports/yearly`, `GET /reports/sales`, `GET /reports/payments`, `GET /reports/products`
- **Reminders**: `GET /reminders`, `GET /reminders/history`, `GET /reminders/{id}`, `POST /reminders/{id}/manual/open`, `POST /reminders/{id}/manual/confirm`, `POST /reminders/{id}/cancel`, `GET/PUT /reminders/settings`
- **WhatsApp**: `GET/PUT /whatsapp/settings`, `POST /whatsapp/test`, `GET /whatsapp/messages`, `GET/POST /webhooks/whatsapp`, `POST /webhooks/fonnte`

Semua endpoint privat mewajibkan header `Authorization: Bearer <access_token>`.
