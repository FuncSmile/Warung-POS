# WarungPOS — Product Requirements Document (PRD)

Versi: 1.0.0 | Target Platform: Android (MVP) | Bahasa: Bahasa Indonesia | Timezone Bisnis: `Asia/Jakarta`

Dokumen spesifikasi sumber lengkap tersedia di root repository:
[WarungPOS — Product Requirements Document (PRD) & Technical Specification (TechSpec).md](../WarungPOS%20%E2%80%94%20Product%20Requirements%20Document%20%28PRD%29%20%26%20Technical%20Specification%20%28TechSpec%29.md).

## Ringkasan 6 Modul MVP
1. **Authentication** — Registrasi owner, login, logout, refresh token rotation, profil & usaha, ubah password.
2. **Product & Customer Management** — Kategori, produk (harga jual, modal opsional, stok opsional, upload gambar opsional, arsip aman), pelanggan (normalisasi E.164, opt-in/opt-out WhatsApp).
3. **Point of Sale (POS)** — Transaksi `CASH` dan `CREDIT`, pembayaran awal opsional, kalkulasi total di backend, snapshot item, `Idempotency-Key`, void dengan refund adjustment.
4. **Debt Management** — Agregasi utang per pelanggan, pembayaran sebagian/pelunasan atomic, penolakan overpayment, pembatalan reminder otomatis saat lunas.
5. **Dashboard & Reports** — Ringkasan harian, bulanan, tahunan, rentang khusus (`Asia/Jakarta`), pemisahan jelas `total_sales` vs `cash_received` vs `new_debt` vs `debt_payments_received` vs `outstanding_debt`, produk terlaris, grafik `fl_chart`.
6. **WhatsApp Integration & Smart Reminder** — Click to Chat, WhatsApp Business Cloud API (server-side encrypted token), webhook verifikasi & HMAC signature + deduplikasi, mode `MANUAL_ONLY`, `AUTOMATIC_ONLY`, `MANUAL_WITH_AUTO_FALLBACK`, persistent worker & recovery.

## Di Luar Scope MVP
Aplikasi khusus pelanggan, marketplace, multi-cabang, manajemen karyawan/multi-role, payment gateway, QRIS terintegrasi, mesin kasir eksternal, double-entry accounting, inventaris kompleks, printer thermal, loyalitas pelanggan, iOS.
