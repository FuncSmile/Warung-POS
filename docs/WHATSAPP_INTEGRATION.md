# WarungPOS — WhatsApp Integration & Smart Reminder Guide

## Dua Metode Pengiriman
1. **Method A — Click to Chat (`url_launcher`)**:
   Format: `https://api.whatsapp.com/send/?phone={DIGITS}&text={ENCODED_MESSAGE}&type=phone_number&app_absent=0`
   Membuka WhatsApp hanya mengubah status menjadi `MANUAL_OPENED`, **bukan** `MANUAL_SENT`. Status `MANUAL_SENT` hanya diberikan setelah owner mengonfirmasi pengiriman secara eksplisit.
2. **Method B — Server-Side WhatsApp Gateway (Fonnte [default] / Meta Cloud API)**:
   Seluruh request dijalankan oleh backend melalui `RoutingWhatsAppProvider`:
   - **Fonnte (default)**: `POST {FONNTE_API_BASE_URL}/send` (default `https://api.fonnte.com/send`), header `Authorization: <device_token>` (tanpa prefix `Bearer`), JSON `{ target, message, countryCode: "62" }`. Cukup mengisi `Device Token` (nomor perangkat opsional). Webhook status Fonnte: `POST /api/v1/webhooks/fonnte?token=<FONNTE_WEBHOOK_TOKEN>` (atau header `x-webhook-token`).
   - **Meta Cloud API (opsional)**: memakai `WHATSAPP_API_VERSION` (default `v22.0`), membutuhkan `Phone Number ID` dan `Access Token`. Webhook Meta: `GET/POST /api/v1/webhooks/whatsapp`.

## Mode Reminder
- `MANUAL_ONLY` (default aman saat akun baru)
- `AUTOMATIC_ONLY` (memerlukan Cloud API terkonfigurasi)
- `MANUAL_WITH_AUTO_FALLBACK` (direkomendasikan setelah Cloud API siap; timer `scheduled_at` dikelola backend)

## Status & Aturan Race Safety
- `PENDING` → `MANUAL_OPENED` → `MANUAL_SENT` (membatalkan fallback otomatis)
- `PENDING`/`MANUAL_OPENED` → `AUTO_PROCESSING` (diklaim atomic via `FOR UPDATE SKIP LOCKED` + validasi 12 syarat Section 11.7) → `AUTO_SENT` → `DELIVERED` → `READ`
- Konfirmasi manual yang datang saat worker sudah mengklaim (`AUTO_PROCESSING`/`AUTO_SENT`/`DELIVERED`/`READ`) ditolak dengan `409 Conflict`.
- Pelunasan penuh membatalkan reminder pending otomatis. Pembayaran sebagian memperbarui saldo pada pesan yang akan dikirim.
- Retry menggunakan exponential backoff: 1, 5, 15, 60 menit (maks 5 percobaan). Error permanen (mis. nomor WA tidak valid) langsung `FAILED`.
- Worker memulihkan job `AUTO_PROCESSING` yang terhenti setelah `WORKER_STUCK_TIMEOUT_SECS`; bila `provider_message_id` sudah tercatat di `reminder_job_attempts`, status dipulihkan ke `AUTO_SENT` tanpa mengirim ulang.
- Event webhook dideduplikasi via `whatsapp_message_events.event_dedup_key` dan status diperbarui secara monotonik (tidak pernah menurunkan `READ` ke `DELIVERED`).
