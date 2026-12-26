# WarungPOS — Testing Guide

## Backend Unit Tests
```bash
cd backend
cargo test --lib
```
Mencakup: Argon2id password hash & policy, AES-256-GCM roundtrip, HMAC webhook signature, normalisasi E.164, URL Click to Chat, format Rupiah, kalkulasi subtotal/total/overflow, status pembayaran, sisa utang, overpayment, dan validasi void.

## Backend Integration Tests (PostgreSQL 16 Nyata — `dev_postgres`)
Pastikan container `dev_postgres` (`127.0.0.1:5432`, user `devuser`, password `devpassword`, database `warungpos_test`) aktif. Dapat di-override via env `TEST_DATABASE_URL`:
```bash
cd backend
cargo test --test core_api_tests
cargo test --test whatsapp_reminder_tests -- --test-threads=1
```
Mencakup seluruh skenario inti (auth rotation, products/customers, tenant isolation, cash/credit, idempotency, snapshot, void refund adjustment, dashboard & reports timezone `Asia/Jakarta`) serta seluruh **18 skenario WhatsApp & Reminder** pada PRD Section 19.3 menggunakan `MockWhatsAppProvider`.

## Flutter Mobile Tests
```bash
cd mobile
flutter analyze
flutter test
```
Mencakup formatter Rupiah & tanggal Indonesia, Click-to-Chat URL, login form, register form, product form, POS cart & idempotency retry, debt detail, reminder countdown, manual confirmation dialog, error state retry, dan refresh token unauthorized reset.
