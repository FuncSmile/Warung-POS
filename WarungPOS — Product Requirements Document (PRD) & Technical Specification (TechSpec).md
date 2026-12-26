# WARUNGPOS
# PRODUCT REQUIREMENTS DOCUMENT (PRD) & TECHNICAL SPECIFICATION (TECHSPEC)

**Dokumen:** PRD & TechSpec  
**Nama Produk:** WarungPOS  
**Versi:** 1.0.0  
**Status:** Development Specification  
**Target Platform:** Android (MVP)  
**Bahasa Aplikasi:** Bahasa Indonesia  
**Target Pengguna:** Pemilik dan pengelola warung kopi  
**Backend:** Rust  
**Mobile:** Flutter / Dart  
**Database:** PostgreSQL  
**Timezone Bisnis:** Asia/Jakarta  

---

# BAGIAN I — PRODUCT REQUIREMENTS DOCUMENT (PRD)

# 1. PRODUCT OVERVIEW

## 1.1 Latar Belakang

Warung kopi dan usaha kecil sering melakukan pencatatan transaksi secara manual menggunakan buku, kertas, atau aplikasi spreadsheet.

Metode tersebut memiliki beberapa keterbatasan:

- Pencatatan transaksi membutuhkan waktu.
- Pemilik usaha kesulitan mengetahui total penjualan.
- Transaksi utang pelanggan berisiko tidak tercatat dengan baik.
- Pemilik kesulitan memantau pembayaran utang secara berkala.
- Riwayat transaksi sulit ditelusuri.
- Pengingat pembayaran kepada pelanggan harus dilakukan secara manual.
- Pemilik usaha tidak memiliki laporan keuangan yang terstruktur.

WarungPOS dikembangkan untuk membantu pemilik usaha melakukan pencatatan transaksi, pengelolaan produk, pemantauan utang pelanggan, dan analisis penjualan melalui satu aplikasi mobile.

## 1.2 Product Vision

Menjadi aplikasi POS sederhana yang membantu UMKM mengelola transaksi, pembayaran, utang pelanggan, dan laporan usaha secara praktis dan terstruktur.

## 1.3 Product Goals

1. Mempermudah pencatatan transaksi penjualan.
2. Mengurangi kesalahan pencatatan keuangan.
3. Mempermudah pengelolaan utang pelanggan.
4. Mempermudah pencatatan pembayaran utang secara bertahap.
5. Menyediakan laporan penjualan dan penerimaan uang.
6. Mengotomatisasi pengiriman informasi transaksi dan pengingat utang melalui WhatsApp.
7. Menyediakan data yang dapat digunakan pemilik usaha untuk mengevaluasi performa bisnis.

## 1.4 Target Pengguna

### Primary User: Owner

Pemilik warung kopi yang mengelola:

- Produk.
- Harga produk.
- Transaksi penjualan.
- Pembayaran tunai.
- Penjualan dengan sistem utang.
- Pembayaran utang pelanggan.
- Laporan usaha.
- Pengaturan WhatsApp.

### Secondary User: Staff

Staff merupakan pengembangan lanjutan.

MVP difokuskan pada satu jenis akun, yaitu pemilik usaha.

Tidak diperlukan sistem multi-role atau manajemen karyawan pada versi MVP.

## 1.5 Platform

MVP menggunakan:

- Android sebagai platform utama.
- Backend REST API.
- PostgreSQL sebagai penyimpanan data.
- WhatsApp sebagai media komunikasi dengan pelanggan.

Pelanggan tidak perlu:

- Mengunduh WarungPOS.
- Membuat akun.
- Login.
- Menginstal aplikasi tambahan.

Seluruh aktivitas pencatatan dilakukan oleh penjual melalui aplikasi WarungPOS.

---

# 2. SCOPE PRODUK

## 2.1 Fitur MVP

MVP memiliki enam modul utama:

| No. | Modul | Deskripsi |
|---|---|---|
| 1 | Authentication | Registrasi, login, dan pengelolaan akun owner |
| 2 | Product Management | Mengelola produk dan harga |
| 3 | Point of Sale | Mencatat transaksi tunai dan utang |
| 4 | Debt Management | Mengelola utang dan pembayaran pelanggan |
| 5 | Dashboard & Reports | Menampilkan statistik usaha |
| 6 | WhatsApp Integration | Mengirim informasi transaksi dan reminder utang |

## 2.2 Fitur di Luar MVP

Fitur berikut tidak menjadi prioritas implementasi awal:

- Aplikasi khusus pelanggan.
- Marketplace.
- Multi-cabang.
- Manajemen karyawan.
- Multi-role permission.
- Integrasi payment gateway.
- QRIS.
- Sinkronisasi dengan mesin kasir eksternal.
- Akuntansi double-entry lengkap.
- Manajemen inventaris kompleks.
- Integrasi printer thermal.
- Program loyalitas pelanggan.
- Multi-platform iOS.

Arsitektur harus memungkinkan pengembangan fitur tersebut pada masa mendatang tanpa mengharuskan perubahan besar pada fondasi sistem.

---

# 3. USER FLOW

## 3.1 Authentication Flow

1. Owner membuka aplikasi.
2. Owner melakukan registrasi.
3. Owner mengisi nama, nama usaha, email, dan password.
4. Backend memvalidasi data.
5. Backend membuat akun owner.
6. Owner melakukan login.
7. Backend memberikan access token dan refresh token.
8. Owner diarahkan ke dashboard.

## 3.2 Product Management Flow

1. Owner membuka halaman Produk.
2. Owner memilih Tambah Produk.
3. Owner mengisi nama produk.
4. Owner memilih kategori.
5. Owner mengisi harga jual.
6. Owner dapat mengisi harga modal secara opsional.
7. Owner dapat mengisi stok secara opsional.
8. Owner menyimpan produk.
9. Backend menyimpan data produk.
10. Produk muncul pada halaman POS.

## 3.3 Cash Transaction Flow

1. Owner membuka halaman POS.
2. Owner memilih produk.
3. Owner menentukan kuantitas.
4. Aplikasi menghitung subtotal.
5. Owner memeriksa total transaksi.
6. Owner memilih metode pembayaran Tunai.
7. Owner mengisi jumlah pembayaran jika diperlukan.
8. Owner menyimpan transaksi.
9. Backend memvalidasi transaksi.
10. Backend menyimpan transaksi dan pembayaran.
11. Status transaksi menjadi PAID.
12. Sistem membuat notifikasi transaksi.
13. Jika WhatsApp diaktifkan, sistem menyediakan pengiriman informasi transaksi.
14. Transaksi muncul di riwayat.

## 3.4 Credit Transaction Flow

1. Owner membuka halaman POS.
2. Owner memilih produk.
3. Owner menentukan kuantitas.
4. Owner memilih atau menambahkan pelanggan.
5. Owner memilih metode pembayaran Utang.
6. Owner menyimpan transaksi.
7. Backend menyimpan transaksi.
8. Backend membuat saldo utang.
9. Status pembayaran menjadi UNPAID.
10. Jika reminder otomatis/manual diaktifkan, sistem membuat reminder job.
11. Transaksi muncul pada halaman Utang.

## 3.5 Debt Payment Flow

1. Owner membuka halaman Utang.
2. Owner memilih pelanggan.
3. Sistem menampilkan seluruh transaksi utang pelanggan.
4. Sistem menampilkan total utang, total pembayaran, dan sisa utang.
5. Owner memilih Bayar Utang.
6. Owner memasukkan jumlah pembayaran.
7. Owner memilih metode pembayaran.
8. Owner menyimpan pembayaran.
9. Backend memvalidasi jumlah pembayaran.
10. Backend menyimpan payment record.
11. Sistem menghitung ulang saldo utang.
12. Status transaksi diperbarui.
13. Sistem membatalkan reminder yang tidak lagi relevan.
14. Sistem membuat konfirmasi pembayaran untuk pelanggan jika pengiriman pesan diaktifkan.

Pembayaran dapat dilakukan sebagian atau seluruhnya.

## 3.6 WhatsApp Reminder Flow

Sistem menyediakan tiga mode:

- MANUAL_ONLY
- AUTOMATIC_ONLY
- MANUAL_WITH_AUTO_FALLBACK

Mode default yang direkomendasikan:

MANUAL_WITH_AUTO_FALLBACK

Alur:

1. Owner mencatat transaksi utang.
2. Sistem membuat reminder job apabila pengaturan reminder aktif.
3. Sistem memulai countdown berdasarkan jadwal backend.
4. Owner dapat memilih Kirim WhatsApp.
5. Aplikasi membuka WhatsApp dengan pesan yang telah disiapkan.
6. Owner mengirim pesan secara manual.
7. Owner kembali ke WarungPOS.
8. Aplikasi meminta konfirmasi apakah pesan telah dikirim.
9. Jika owner mengonfirmasi sebelum fallback diproses, status menjadi MANUAL_SENT.
10. Automatic fallback dibatalkan.
11. Jika tidak ada konfirmasi sampai batas waktu, backend memproses automatic fallback melalui WhatsApp Cloud API.
12. Status pengiriman diperbarui berdasarkan respons API dan webhook.

Penting:

Membuka WhatsApp tidak berarti pesan telah terkirim.

Aplikasi tidak dapat memastikan pengiriman manual secara otomatis. Status MANUAL_SENT berdasarkan konfirmasi pemilik usaha.

---

# 4. FUNCTIONAL REQUIREMENTS

## FR-001 — Authentication

Sistem harus menyediakan:

- Registrasi owner.
- Login.
- Logout.
- Refresh token.
- Melihat profil.
- Mengubah profil.
- Mengubah password.

Validasi:

- Email harus valid.
- Email harus unik.
- Password harus memenuhi kebijakan keamanan.
- Password disimpan dalam bentuk hash.
- Endpoint privat harus memerlukan autentikasi.

## FR-002 — Product Management

Owner dapat:

- Melihat daftar produk.
- Menambahkan produk.
- Mengubah produk.
- Mengarsipkan produk.
- Mengaktifkan produk.
- Menonaktifkan produk.
- Mencari produk.
- Memfilter produk berdasarkan kategori.

Data produk:

- Nama produk.
- Kategori.
- Harga jual.
- Harga modal (opsional).
- Stok (opsional).
- Gambar (opsional).
- Status aktif.

Aturan:

- Produk nonaktif tidak dapat ditambahkan ke transaksi baru.
- Produk yang sudah pernah digunakan pada transaksi tidak boleh dihapus secara permanen.
- Nama dan harga produk harus disimpan sebagai snapshot pada detail transaksi.
- Jika stok tidak digunakan, transaksi tidak boleh gagal karena stok tidak tersedia.

## FR-003 — Customer Management

Owner dapat:

- Menambahkan pelanggan.
- Melihat pelanggan.
- Mengubah data pelanggan.
- Mencari pelanggan.
- Melihat riwayat transaksi pelanggan.
- Melihat saldo utang pelanggan.

Data pelanggan:

- Nama.
- Nomor telepon.
- Nomor WhatsApp.
- Status persetujuan menerima pesan.
- Sumber persetujuan.
- Waktu persetujuan.
- Waktu opt-out.
- Status aktif.

Nomor telepon tidak wajib untuk semua pelanggan.

Namun, nomor WhatsApp wajib tersedia sebelum pengiriman pesan WhatsApp dilakukan.

Normalisasi nomor telepon harus mendukung format internasional E.164.

Contoh:

081234567890 menjadi +6281234567890.

Jangan menggunakan nama pelanggan sebagai satu-satunya identitas untuk menggabungkan data pelanggan.

## FR-004 — Point of Sale

Sistem harus menyediakan halaman POS.

Fitur:

- Memilih produk.
- Menentukan kuantitas.
- Mengubah kuantitas.
- Menghapus produk dari keranjang.
- Melihat subtotal.
- Melihat total transaksi.
- Memilih pelanggan.
- Memilih tipe pembayaran.
- Menyimpan transaksi.

Tipe transaksi:

- CASH
- CREDIT

Status pembayaran:

- UNPAID
- PARTIAL
- PAID

Status transaksi:

- ACTIVE
- VOIDED

Aturan:

1. Total transaksi dihitung backend.
2. Harga produk menggunakan snapshot saat transaksi dibuat.
3. Kuantitas harus lebih dari nol.
4. Produk harus aktif saat transaksi dibuat.
5. Total tidak boleh negatif.
6. Transaksi tunai harus memiliki payment record.
7. Transaksi utang dapat memiliki pembayaran awal sebagian.
8. Transaksi yang telah disimpan tidak boleh dihapus secara permanen.

## FR-005 — Debt Management

Sistem harus menampilkan:

- Total utang.
- Total pembayaran.
- Sisa utang.
- Daftar pelanggan berutang.
- Riwayat utang.
- Riwayat pembayaran.
- Status pembayaran.

Owner dapat:

- Membuka detail utang pelanggan.
- Melakukan pembayaran.
- Melakukan pembayaran sebagian.
- Melunasi utang.
- Melihat histori pembayaran.

Perhitungan:

remaining_debt = total_amount - total_paid

Status:

- UNPAID: total_paid = 0.
- PARTIAL: 0 < total_paid < total_amount.
- PAID: total_paid = total_amount.

Pembayaran yang melebihi sisa utang harus ditolak.

## FR-006 — Dashboard & Reports

Dashboard harus menyediakan informasi:

### Daily Report

- Total penjualan hari ini.
- Total uang diterima hari ini.
- Total transaksi hari ini.
- Total utang baru hari ini.
- Total pembayaran utang hari ini.
- Produk terlaris.
- Daftar transaksi terbaru.

### Monthly Report

- Total penjualan bulan berjalan.
- Total uang diterima.
- Total utang baru.
- Total pembayaran utang.
- Saldo utang saat ini.
- Grafik penjualan harian.
- Produk terlaris.

### Yearly Report

- Total penjualan tahun berjalan.
- Total uang diterima.
- Total utang baru.
- Total pembayaran utang.
- Saldo utang saat ini.
- Grafik penjualan bulanan.
- Produk terlaris.

Filter laporan:

- Hari ini.
- Kemarin.
- 7 hari.
- 30 hari.
- Bulan ini.
- Tahun ini.
- Rentang tanggal khusus.

### Financial Definitions

PENTING:

Penjualan tidak sama dengan uang yang diterima.

Total penjualan:

Jumlah total transaksi ACTIVE dalam periode berdasarkan waktu transaksi.

Cash received:

Jumlah pembayaran yang benar-benar diterima dalam periode, baik dari transaksi tunai maupun pembayaran utang.

New debt:

Jumlah nilai transaksi kredit baru dalam periode.

Debt payment received:

Jumlah pembayaran atas transaksi kredit yang diterima dalam periode.

Outstanding debt:

Jumlah seluruh sisa utang dari transaksi ACTIVE.

Pembayaran utang tidak boleh dihitung sebagai penjualan baru.

## FR-007 — WhatsApp Integration

Sistem mendukung:

1. Informasi transaksi.
2. Konfirmasi pembayaran.
3. Reminder utang.
4. Riwayat pengiriman pesan.

Metode:

- WhatsApp Click to Chat.
- WhatsApp Business Cloud API.

Semua credential WhatsApp harus disimpan di backend.

Flutter tidak boleh menyimpan access token WhatsApp Business.

Pengiriman pesan harus menghormati persetujuan pelanggan.

Sistem harus mendukung opt-in dan opt-out.

---

# 5. BUSINESS RULES

## BR-001 — Financial Integrity

Semua operasi keuangan harus dijalankan menggunakan database transaction.

Jangan menggunakan floating point untuk perhitungan uang.

Gunakan NUMERIC/DECIMAL di PostgreSQL dan integer dalam satuan rupiah terkecil atau decimal-safe representation pada aplikasi.

Rekomendasi:

Simpan nominal rupiah sebagai BIGINT karena mata uang MVP menggunakan Rupiah tanpa pecahan.

Contoh:

Rp25.000 disimpan sebagai 25000.

Pastikan rentang nilai tervalidasi agar tidak terjadi overflow.

## BR-002 — Payment Calculation

Misalnya:

Total transaksi = Rp50.000.

Pembayaran pertama = Rp20.000.

Sisa utang = Rp30.000.

Status = PARTIAL.

Pembayaran kedua = Rp30.000.

Sisa utang = Rp0.

Status = PAID.

Setiap pembayaran disimpan sebagai record baru.

Jangan menimpa pembayaran sebelumnya.

## BR-003 — Cash Transaction

Transaksi CASH harus memiliki payment record.

Jika total transaksi Rp30.000 dan dibayar penuh:

- total_amount = 30000.
- total_paid = 30000.
- remaining_debt = 0.
- payment_status = PAID.

## BR-004 — Credit Transaction

Transaksi CREDIT dapat memiliki pembayaran awal.

Contoh:

- Total transaksi: Rp100.000.
- Pembayaran awal: Rp20.000.
- Sisa utang: Rp80.000.
- Status: PARTIAL.

## BR-005 — Transaction Void

Transaksi tidak boleh dihapus permanen.

Gunakan proses void.

Ketika transaksi di-void:

- Simpan alasan pembatalan.
- Simpan waktu pembatalan.
- Simpan owner yang melakukan pembatalan.
- Transaksi dikeluarkan dari laporan transaksi aktif.
- Reminder yang terkait dibatalkan.
- Dampak pembayaran harus direkonsiliasi.

Jika transaksi sudah memiliki pembayaran, sistem harus membuat proses refund atau penyesuaian yang tercatat, bukan menghapus payment record.

## BR-006 — Customer Debt Aggregation

Jika pelanggan memiliki beberapa transaksi utang:

Sistem harus menampilkan total seluruh sisa utang.

Contoh:

| Transaksi | Sisa Utang |
|---|---:|
| TRX-001 | Rp20.000 |
| TRX-002 | Rp15.000 |
| TRX-003 | Rp10.000 |
| Total | Rp45.000 |

Reminder dapat menginformasikan total utang pelanggan sebesar Rp45.000.

Jangan mengirim banyak reminder terpisah jika satu reminder agregat sudah mencukupi.

## BR-007 — Timezone

Semua timestamp disimpan menggunakan TIMESTAMPTZ.

Backend menggunakan UTC untuk penyimpanan waktu.

Laporan dan tampilan bisnis menggunakan Asia/Jakarta.

Batas hari, bulan, dan tahun harus dihitung berdasarkan timezone bisnis, bukan timezone server.

---

# 6. NON-FUNCTIONAL REQUIREMENTS

## NFR-001 — Security

- HTTPS wajib.
- Password menggunakan Argon2id.
- JWT harus memiliki masa berlaku.
- Refresh token harus dapat dicabut.
- Validasi input di backend.
- Rate limiting untuk endpoint sensitif.
- Proteksi SQL injection menggunakan SQLx parameterized queries.
- Semua data harus diisolasi berdasarkan user_id.
- Credential WhatsApp harus dienkripsi.
- Webhook harus memvalidasi signature.
- Jangan mencatat password, access token, atau secret ke log.

## NFR-002 — Reliability

- Transaksi keuangan harus atomic.
- Kegagalan WhatsApp tidak boleh membatalkan transaksi.
- Background worker harus dapat melanjutkan pekerjaan setelah restart.
- Reminder tidak boleh terkirim ganda karena scheduler berjalan bersamaan.
- Error harus dicatat.
- Operasi yang gagal harus memiliki mekanisme retry terbatas.

## NFR-003 — Performance

Target awal:

- API CRUD normal: p95 di bawah 500 ms pada lingkungan deployment yang memadai.
- Dashboard: p95 di bawah 1.5 detik pada dataset awal.
- Pagination untuk daftar transaksi dan pelanggan.
- Index database untuk kolom pencarian dan filtering.

Target tersebut merupakan sasaran pengujian, bukan jaminan performa tanpa pengukuran.

## NFR-004 — Maintainability

- Modular architecture.
- Pemisahan domain logic dan HTTP handler.
- Database migration.
- Automated testing.
- OpenAPI documentation.
- Structured logging.
- Environment-based configuration.

## NFR-005 — Availability

Target awal ketersediaan layanan adalah 99.5% per bulan, dengan monitoring dan backup yang memadai.

MVP belum menjanjikan offline-first penuh.

Jika koneksi terputus, aplikasi harus menampilkan error dengan jelas dan mencegah transaksi dikirim berulang tanpa idempotency protection.

---

# BAGIAN II — TECHNICAL SPECIFICATION

# 7. SYSTEM ARCHITECTURE

## 7.1 High-Level Architecture

```mermaid
flowchart TD
    OWNER[Shop Owner]
    MOBILE[Flutter Mobile App]

    API[Rust API - Axum]
    AUTH[Authentication Module]
    PRODUCT[Product Module]
    POS[POS Module]
    DEBT[Debt Module]
    REPORT[Reporting Module]
    WHATSAPP[WhatsApp Module]

    DB[(PostgreSQL)]
    WORKER[Background Worker]
    WAAPI[WhatsApp Cloud API]
    WEBHOOK[WhatsApp Webhook]

    OWNER --> MOBILE
    MOBILE -->|HTTPS REST API| API

    API --> AUTH
    API --> PRODUCT
    API --> POS
    API --> DEBT
    API --> REPORT
    API --> WHATSAPP

    AUTH --> DB
    PRODUCT --> DB
    POS --> DB
    DEBT --> DB
    REPORT --> DB
    WHATSAPP --> DB

    DB --> WORKER
    WORKER --> WAAPI

    WAAPI --> WEBHOOK
    WEBHOOK --> API
```

## 7.2 Architecture Principles

1. Flutter hanya menangani presentation dan interaksi pengguna.
2. Backend menjadi sumber kebenaran seluruh perhitungan bisnis.
3. PostgreSQL menjadi sumber data utama.
4. Financial operations harus atomic.
5. WhatsApp delivery diproses secara asynchronous.
6. Semua data memiliki tenant ownership.
7. Background job harus persistent.
8. API harus versioned.

## 7.3 Recommended Stack

### Mobile

| Component | Technology |
|---|---|
| Framework | Flutter |
| Language | Dart |
| State Management | Riverpod |
| HTTP Client | Dio |
| Routing | GoRouter |
| Secure Storage | Flutter Secure Storage |
| Local Database | SQLite/Drift, jika diperlukan |
| URL Launcher | url_launcher |
| Charts | fl_chart |
| Image Handling | image_picker |

### Backend

| Component | Technology |
|---|---|
| Language | Rust |
| HTTP Framework | Axum |
| Async Runtime | Tokio |
| Database | PostgreSQL |
| Database Access | SQLx |
| Serialization | Serde |
| Validation | validator atau validasi domain |
| Authentication | JWT |
| Password Hash | Argon2 |
| Logging | tracing |
| OpenAPI | utoipa |
| Configuration | config / dotenvy |
| Background Jobs | Persistent PostgreSQL-based worker |
| API Documentation | Swagger UI / OpenAPI |

### Infrastructure

| Component | Technology |
|---|---|
| Container | Docker |
| Orchestration | Docker Compose |
| Reverse Proxy | Nginx |
| Database | PostgreSQL |
| TLS | Let's Encrypt |
| Monitoring | Structured logs + health checks |
| Backup | PostgreSQL backup |

Redis tidak wajib pada MVP.

Jika diperlukan untuk caching atau distributed queue pada skala lebih besar, Redis dapat ditambahkan tanpa mengubah domain bisnis.

---

# 8. BACKEND ARCHITECTURE

## 8.1 Architectural Style

Gunakan modular monolith.

Jangan memulai dengan microservices.

Backend dibagi menjadi modul domain:

```text
backend/
├── Cargo.toml
├── Cargo.lock
├── .env.example
├── Dockerfile
├── migrations/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── config/
│   ├── infrastructure/
│   │   ├── database.rs
│   │   ├── logging.rs
│   │   ├── security.rs
│   │   └── http.rs
│   ├── middleware/
│   │   ├── auth.rs
│   │   ├── rate_limit.rs
│   │   └── tenant.rs
│   ├── modules/
│   │   ├── auth/
│   │   │   ├── handler.rs
│   │   │   ├── service.rs
│   │   │   ├── repository.rs
│   │   │   ├── dto.rs
│   │   │   └── model.rs
│   │   ├── users/
│   │   ├── products/
│   │   ├── customers/
│   │   ├── transactions/
│   │   ├── payments/
│   │   ├── debts/
│   │   ├── reports/
│   │   ├── reminders/
│   │   └── whatsapp/
│   ├── jobs/
│   │   ├── scheduler.rs
│   │   ├── reminder_worker.rs
│   │   └── message_worker.rs
│   └── routes/
│       └── mod.rs
└── tests/
```

## 8.2 Layer Responsibilities

### Handler

Bertanggung jawab untuk:

- Menerima HTTP request.
- Parsing request.
- Validasi format input.
- Memanggil service.
- Mengembalikan HTTP response.

Handler tidak boleh berisi perhitungan bisnis yang kompleks.

### Service

Bertanggung jawab untuk:

- Business logic.
- Validasi domain.
- Database transaction orchestration.
- Menentukan status transaksi.
- Menghitung saldo utang.
- Mengatur pembuatan reminder.

### Repository

Bertanggung jawab untuk:

- Query PostgreSQL.
- Insert.
- Update.
- Select.
- Delete terbatas jika sesuai aturan domain.

### Model

Berisi representasi domain dan database.

### DTO

Berisi struktur request dan response API.

Jangan mengekspos database model secara langsung kepada client.

---

# 9. DATABASE DESIGN

Gunakan UUID sebagai primary key.

Semua tabel bisnis harus memiliki user_id untuk isolasi tenant.

## 9.1 users

```sql
CREATE TABLE users (
    id UUID PRIMARY KEY,
    name VARCHAR(150) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## 9.2 shops

```sql
CREATE TABLE shops (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    name VARCHAR(150) NOT NULL,
    phone VARCHAR(30),
    address TEXT,
    timezone VARCHAR(50) NOT NULL DEFAULT 'Asia/Jakarta',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## 9.3 refresh_tokens

```sql
CREATE TABLE refresh_tokens (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    token_hash TEXT NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

Simpan hash refresh token, bukan token mentah.

## 9.4 categories

```sql
CREATE TABLE categories (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    name VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, name)
);
```

## 9.5 products

```sql
CREATE TABLE products (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    category_id UUID REFERENCES categories(id),
    name VARCHAR(150) NOT NULL,
    selling_price BIGINT NOT NULL CHECK (selling_price >= 0),
    cost_price BIGINT CHECK (cost_price >= 0),
    stock INTEGER CHECK (stock >= 0),
    image_url TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

Stock NULL berarti fitur stok tidak digunakan untuk produk tersebut.

## 9.6 customers

```sql
CREATE TABLE customers (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    name VARCHAR(150) NOT NULL,
    phone VARCHAR(30),
    whatsapp_phone VARCHAR(30),
    whatsapp_opt_in BOOLEAN NOT NULL DEFAULT FALSE,
    whatsapp_opt_in_source VARCHAR(100),
    whatsapp_opt_in_at TIMESTAMPTZ,
    whatsapp_opt_out_at TIMESTAMPTZ,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

Opt-in harus didasarkan pada persetujuan yang benar-benar diberikan pelanggan.

Jangan menganggap nomor telepon yang diberikan otomatis berarti pelanggan menyetujui pesan pemasaran atau reminder otomatis.

## 9.7 transactions

```sql
CREATE TABLE transactions (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    customer_id UUID REFERENCES customers(id),

    transaction_number VARCHAR(50) NOT NULL,

    transaction_type VARCHAR(20) NOT NULL
        CHECK (transaction_type IN ('CASH', 'CREDIT')),

    total_amount BIGINT NOT NULL CHECK (total_amount >= 0),

    payment_status VARCHAR(20) NOT NULL
        CHECK (payment_status IN ('UNPAID', 'PARTIAL', 'PAID')),

    transaction_status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE'
        CHECK (transaction_status IN ('ACTIVE', 'VOIDED')),

    notes TEXT,

    void_reason TEXT,
    voided_at TIMESTAMPTZ,
    voided_by UUID REFERENCES users(id),

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    UNIQUE(user_id, transaction_number)
);
```

## 9.8 transaction_items

```sql
CREATE TABLE transaction_items (
    id UUID PRIMARY KEY,
    transaction_id UUID NOT NULL REFERENCES transactions(id),
    product_id UUID REFERENCES products(id),

    product_name VARCHAR(150) NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity > 0),

    unit_price BIGINT NOT NULL CHECK (unit_price >= 0),
    subtotal BIGINT NOT NULL CHECK (subtotal >= 0)
);
```

Nama produk dan harga harus menjadi snapshot.

## 9.9 transaction_payments

```sql
CREATE TABLE transaction_payments (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    transaction_id UUID NOT NULL REFERENCES transactions(id),

    amount BIGINT NOT NULL CHECK (amount > 0),

    payment_method VARCHAR(30) NOT NULL,
    notes TEXT,

    paid_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

Contoh payment_method:

- CASH
- BANK_TRANSFER
- QRIS
- OTHER

MVP dapat menggunakan CASH dan BANK_TRANSFER terlebih dahulu.

Penyebutan QRIS di sini hanya kategori pencatatan pembayaran, bukan integrasi payment gateway.

## 9.10 whatsapp_settings

```sql
CREATE TABLE whatsapp_settings (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL UNIQUE REFERENCES users(id),

    is_enabled BOOLEAN NOT NULL DEFAULT FALSE,

    phone_number_id TEXT,
    business_account_id TEXT,

    encrypted_access_token TEXT,

    connection_status VARCHAR(30) NOT NULL DEFAULT 'NOT_CONNECTED',

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

Token wajib dienkripsi menggunakan secret key backend.

## 9.11 reminder_settings

```sql
CREATE TABLE reminder_settings (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL UNIQUE REFERENCES users(id),

    is_enabled BOOLEAN NOT NULL DEFAULT FALSE,

    delivery_mode VARCHAR(40) NOT NULL DEFAULT 'MANUAL_ONLY',

    fallback_enabled BOOLEAN NOT NULL DEFAULT FALSE,

    fallback_delay_minutes INTEGER NOT NULL DEFAULT 60
        CHECK (fallback_delay_minutes BETWEEN 1 AND 10080),

    reminder_template VARCHAR(100),

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

Default fallback tidak boleh aktif sebelum owner menyetujui dan menyelesaikan konfigurasi WhatsApp yang dibutuhkan.

## 9.12 reminder_jobs

```sql
CREATE TABLE reminder_jobs (
    id UUID PRIMARY KEY,

    user_id UUID NOT NULL REFERENCES users(id),
    customer_id UUID NOT NULL REFERENCES customers(id),

    reminder_type VARCHAR(40) NOT NULL,

    delivery_mode VARCHAR(40) NOT NULL,

    status VARCHAR(40) NOT NULL DEFAULT 'PENDING',

    scheduled_at TIMESTAMPTZ,

    manual_opened_at TIMESTAMPTZ,
    manual_confirmed_at TIMESTAMPTZ,

    auto_claimed_at TIMESTAMPTZ,
    auto_sent_at TIMESTAMPTZ,

    provider_message_id TEXT,

    attempt_count INTEGER NOT NULL DEFAULT 0,
    max_attempts INTEGER NOT NULL DEFAULT 5,

    next_retry_at TIMESTAMPTZ,

    error_message TEXT,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

Tambahkan index:

```sql
CREATE INDEX idx_reminder_jobs_pending
ON reminder_jobs(status, scheduled_at);

CREATE INDEX idx_reminder_jobs_customer
ON reminder_jobs(user_id, customer_id);

CREATE INDEX idx_reminder_jobs_retry
ON reminder_jobs(status, next_retry_at);
```

Tambahkan tabel reminder_job_transactions untuk menghubungkan reminder agregat dengan transaksi utang:

```sql
CREATE TABLE reminder_job_transactions (
    reminder_job_id UUID NOT NULL REFERENCES reminder_jobs(id),
    transaction_id UUID NOT NULL REFERENCES transactions(id),

    PRIMARY KEY(reminder_job_id, transaction_id)
);
```

Tabel ini berguna untuk membatalkan reminder ketika transaksi terkait dilunasi atau di-void.

## 9.13 whatsapp_message_logs

```sql
CREATE TABLE whatsapp_message_logs (
    id UUID PRIMARY KEY,

    user_id UUID NOT NULL REFERENCES users(id),
    customer_id UUID REFERENCES customers(id),
    transaction_id UUID REFERENCES transactions(id),
    reminder_job_id UUID REFERENCES reminder_jobs(id),

    recipient_phone VARCHAR(30) NOT NULL,

    message_type VARCHAR(50) NOT NULL,
    delivery_method VARCHAR(30) NOT NULL,

    template_name VARCHAR(100),

    message_content TEXT,

    status VARCHAR(30) NOT NULL,

    provider_message_id TEXT,

    error_message TEXT,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## 9.14 whatsapp_message_events

Simpan webhook event secara terpisah agar status pesan dapat diaudit.

Kolom minimal:

- id.
- provider_message_id.
- event_type.
- event_payload.
- received_at.

Buat unique constraint atau mekanisme deduplikasi berdasarkan identitas event yang tersedia.

## 9.15 outbox_events

Gunakan transactional outbox untuk pekerjaan asynchronous.

```sql
CREATE TABLE outbox_events (
    id UUID PRIMARY KEY,

    user_id UUID NOT NULL REFERENCES users(id),

    event_type VARCHAR(100) NOT NULL,

    aggregate_id UUID NOT NULL,

    payload JSONB NOT NULL,

    status VARCHAR(20) NOT NULL DEFAULT 'PENDING',

    attempt_count INTEGER NOT NULL DEFAULT 0,

    next_retry_at TIMESTAMPTZ,

    processed_at TIMESTAMPTZ,

    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

Outbox event harus dibuat dalam transaksi database yang sama dengan perubahan bisnis yang memicu event tersebut.

## 9.16 Database Constraints and Tenant Isolation

AI agent wajib memperhatikan:

- Setiap query data bisnis harus dibatasi berdasarkan user_id.
- Jangan menerima user_id pemilik data dari request body sebagai sumber otoritas.
- user_id diambil dari authenticated claims.
- Gunakan composite foreign key atau validasi kepemilikan di service/repository untuk mencegah hubungan lintas tenant.
- Semua tabel transaksi dan pembayaran harus mempertahankan konsistensi tenant.
- Pertimbangkan PostgreSQL Row-Level Security sebagai lapisan pertahanan tambahan.

---

# 10. FINANCIAL DOMAIN LOGIC

## 10.1 Source of Truth

Saldo utang tidak disimpan sebagai angka yang dapat diedit secara bebas.

Saldo harus dihitung dari transaksi dan payment records.

```text
total_paid = SUM(transaction_payments.amount)

remaining_debt = total_amount - total_paid
```

Jika diperlukan caching, cached balance harus dapat direkonsiliasi dengan data sumber.

## 10.2 Payment Service

Pseudocode:

```text
BEGIN DATABASE TRANSACTION

1. Lock transaction row.
2. Verify transaction belongs to authenticated user.
3. Verify transaction status is ACTIVE.
4. Calculate current total_paid.
5. Calculate remaining_debt.
6. Validate payment amount > 0.
7. Reject if payment amount > remaining_debt.
8. Insert transaction_payments.
9. Recalculate total_paid.
10. Update payment_status.
11. Create WhatsApp notification outbox event if enabled.
12. Cancel or update related reminders if necessary.

COMMIT
```

Jangan memisahkan proses insert payment dan update payment status menjadi operasi yang tidak atomic.

## 10.3 Transaction Creation

Pseudocode:

```text
BEGIN DATABASE TRANSACTION

1. Validate authenticated user.
2. Validate products belong to user.
3. Validate all products are active.
4. Load current product prices.
5. Calculate transaction total on backend.
6. Create transaction.
7. Create transaction_items snapshots.
8. If CASH:
   - Validate payment amount.
   - Create payment record.
9. If CREDIT:
   - Create payment record if initial payment > 0.
10. Calculate payment status.
11. Create outbox event for transaction notification.
12. If eligible and configured:
   - Create debt reminder job.
13. COMMIT
```

WhatsApp tidak dipanggil secara langsung dalam database transaction.

## 10.4 Void Transaction

Pseudocode:

```text
BEGIN DATABASE TRANSACTION

1. Lock transaction.
2. Verify ownership.
3. Verify transaction is ACTIVE.
4. Validate void reason.
5. Record void metadata.
6. Change transaction_status to VOIDED.
7. Cancel related pending reminders.
8. Create audit/outbox event.
9. COMMIT
```

Untuk transaksi dengan pembayaran, sistem harus menangani refund atau penyesuaian secara eksplisit.

---

# 11. WHATSAPP INTEGRATION SPECIFICATION

# 11.1 Integration Methods

Dua metode wajib tersedia.

### Method A — Click to Chat

Digunakan untuk pengiriman manual oleh owner.

Format:

```text
https://api.whatsapp.com/send/?phone={PHONE}&text={ENCODED_MESSAGE}&type=phone_number&app_absent=0
```

Implementasi Flutter menggunakan url_launcher.

Pesan harus di-URL-encode dengan benar.

### Method B — WhatsApp Business Cloud API

Digunakan untuk pengiriman otomatis.

Semua request dilakukan oleh backend.

Jangan mengirim request Cloud API langsung dari Flutter.

Gunakan dokumentasi resmi Meta sebagai referensi implementasi API, template, webhook, dan kebijakan pesan:

https://developers.facebook.com/docs/whatsapp/cloud-api/

Jangan mengasumsikan endpoint, versi Graph API, atau struktur payload selalu tetap. Simpan versi API melalui konfigurasi backend dan ikuti dokumentasi resmi yang berlaku ketika integrasi dikembangkan.

# 11.2 Transaction Notification

Notifikasi transaksi berbeda dengan reminder utang.

### Cash Transaction

Pesan dapat berisi:

- Nama pelanggan.
- Nama toko.
- Nomor transaksi.
- Daftar produk.
- Total transaksi.
- Jumlah pembayaran.
- Status pembayaran: PAID.

### Credit Transaction

Pesan dapat berisi:

- Nama pelanggan.
- Nama toko.
- Nomor transaksi.
- Daftar produk.
- Total transaksi.
- Pembayaran awal.
- Sisa utang.
- Status pembayaran.

Pengiriman hanya dilakukan jika owner mengaktifkan notifikasi dan pelanggan memenuhi persyaratan persetujuan pesan.

# 11.3 Debt Payment Confirmation

Setelah pembayaran utang berhasil:

Pesan berisi:

- Nama pelanggan.
- Jumlah pembayaran.
- Total pembayaran kumulatif.
- Sisa utang.
- Status pembayaran.

Pengiriman pesan harus asynchronous.

Kegagalan pesan tidak boleh membatalkan pembayaran.

# 11.4 Reminder Modes

Sediakan tiga mode:

### MANUAL_ONLY

- Owner mengirim reminder sendiri.
- Tidak ada automatic fallback.
- Reminder dapat dibuka melalui Click to Chat.

### AUTOMATIC_ONLY

- Backend mengirim reminder melalui Cloud API.
- Tidak menunggu tindakan manual.
- Harus memenuhi seluruh syarat pengiriman otomatis.

### MANUAL_WITH_AUTO_FALLBACK

- Owner mendapat kesempatan mengirim manual.
- Timer backend berjalan.
- Jika belum ada konfirmasi manual sampai batas waktu, backend mengirim otomatis.

Default yang direkomendasikan:

```json
{
  "is_enabled": false,
  "delivery_mode": "MANUAL_ONLY",
  "fallback_enabled": false,
  "fallback_delay_minutes": 60
}
```

Owner harus mengaktifkan dan menyelesaikan konfigurasi sebelum automatic fallback dapat digunakan.

# 11.5 Reminder Scheduling

Ketika reminder dibuat:

```text
created_at = current_timestamp
scheduled_at = created_at + fallback_delay_minutes
status = PENDING
```

Timer dimulai saat reminder job dibuat, bukan saat aplikasi Flutter membuka halaman reminder.

Backend bertanggung jawab menjalankan scheduler.

Jangan menggunakan Dart Timer atau Future.delayed sebagai sumber kebenaran timer.

# 11.6 Reminder Status

Gunakan status berikut:

| Status | Keterangan |
|---|---|
| PENDING | Menunggu tindakan atau jadwal |
| MANUAL_OPENED | WhatsApp dibuka oleh owner |
| MANUAL_SENT | Owner mengonfirmasi pengiriman manual |
| AUTO_PROCESSING | Worker mengklaim pekerjaan |
| AUTO_SENT | Cloud API menerima request pengiriman |
| DELIVERED | Webhook mengonfirmasi pesan diterima |
| READ | Webhook mengonfirmasi pesan dibaca |
| FAILED | Pengiriman gagal setelah batas retry |
| CANCELLED | Reminder dibatalkan |

AUTO_SENT tidak sama dengan DELIVERED.

MANUAL_SENT merupakan konfirmasi dari owner, bukan bukti delivery dari WhatsApp.

# 11.7 Automatic Fallback Validation

Sebelum mengirim pesan otomatis, backend wajib memeriksa:

1. Reminder masih eligible.
2. Reminder belum dikonfirmasi manual.
3. Reminder belum dibatalkan.
4. Sisa utang pelanggan lebih dari nol.
5. Pelanggan masih aktif.
6. Pelanggan memiliki nomor WhatsApp valid.
7. Pelanggan telah memberikan opt-in.
8. Pelanggan belum melakukan opt-out.
9. Owner masih mengaktifkan fallback.
10. WhatsApp Cloud API telah terkonfigurasi.
11. Template pesan telah disetujui jika dibutuhkan.
12. Tidak ada reminder duplikat yang sedang diproses.

Jika salah satu syarat tidak terpenuhi, jangan mengirim pesan.

# 11.8 Atomic Reminder Claiming

Gunakan database locking atau conditional update.

Contoh:

```sql
UPDATE reminder_jobs
SET
    status = 'AUTO_PROCESSING',
    auto_claimed_at = NOW(),
    updated_at = NOW()
WHERE
    id = $1
    AND status IN ('PENDING', 'MANUAL_OPENED')
    AND scheduled_at <= NOW()
RETURNING *;
```

Jika tidak ada baris yang dikembalikan, worker tidak boleh mengirim pesan.

Namun, query tersebut hanyalah bagian dari mekanisme claim.

Implementasi produksi wajib menggabungkan:

- Locking reminder.
- Pemeriksaan konfigurasi owner.
- Pemeriksaan saldo utang terbaru.
- Pemeriksaan consent pelanggan.
- Pemeriksaan pembatalan.
- Penyimpanan attempt.
- Atomic state transition.

Jangan memanggil provider sebelum pekerjaan berhasil diklaim.

Untuk menghindari race antara worker, pembayaran utang, dan konfirmasi manual, tentukan urutan locking yang konsisten dan jalankan validasi penting dalam database transaction.

# 11.9 Manual Confirmation

Endpoint:

```http
POST /api/v1/reminders/{id}/manual/confirm
```

Backend hanya menerima konfirmasi jika reminder belum diklaim atau diselesaikan oleh jalur otomatis.

Jika worker sudah mengklaim reminder:

- Jangan mengubah status menjadi MANUAL_SENT.
- Kembalikan conflict response.
- Tampilkan informasi kepada owner bahwa reminder sedang diproses otomatis.

Jika owner belum menekan Send di WhatsApp, jangan mengizinkan status MANUAL_SENT.

# 11.10 Debt Changes During Countdown

Jika pelanggan melunasi seluruh utang:

- Batalkan reminder pending yang sudah tidak diperlukan.
- Worker harus memeriksa ulang saldo sebelum mengirim.
- Jangan mengirim reminder dengan saldo nol.

Jika pelanggan melakukan pembayaran sebagian:

- Perbarui saldo.
- Reminder tetap dapat berjalan.
- Isi pesan harus menggunakan saldo terbaru.

Jika owner menonaktifkan fallback:

- Reminder yang belum diproses tidak boleh otomatis dikirim.
- Perubahan konfigurasi harus segera diperiksa oleh worker.

# 11.11 Message Template

Contoh informasi reminder:

```text
Halo {{customer_name}},

Kami ingin mengingatkan bahwa masih terdapat
sisa pembayaran di {{shop_name}}.

Total utang: {{total_debt}}
Total pembayaran: {{total_paid}}
Sisa pembayaran: {{remaining_debt}}

Jika sudah melakukan pembayaran, silakan abaikan
pesan ini atau hubungi kami jika terdapat ketidaksesuaian.

Terima kasih.
```

Template di atas adalah contoh konten, bukan jaminan bahwa Meta akan menyetujuinya sebagai template kategori tertentu.

Template otomatis harus didaftarkan dan disetujui sesuai kebijakan Meta yang berlaku.

# 11.12 Retry Policy

Gunakan exponential backoff.

Contoh:

- Attempt 1: langsung.
- Attempt 2: setelah 1 menit.
- Attempt 3: setelah 5 menit.
- Attempt 4: setelah 15 menit.
- Attempt 5: setelah 60 menit.

Batasi jumlah percobaan.

Jangan retry tanpa batas.

Simpan:

- Attempt number.
- Timestamp.
- HTTP status.
- Provider error code.
- Error message.
- Provider message ID jika tersedia.

Bedakan kegagalan sementara dan permanen.

Kesalahan nomor tidak valid atau opt-out tidak boleh terus di-retry.

---

# 12. REST API SPECIFICATION

Base URL:

```text
/api/v1
```

Semua endpoint privat menggunakan:

```http
Authorization: Bearer <access_token>
```

## 12.1 Authentication

| Method | Endpoint | Deskripsi |
|---|---|---|
| POST | /auth/register | Registrasi |
| POST | /auth/login | Login |
| POST | /auth/refresh | Refresh token |
| POST | /auth/logout | Logout |
| GET | /auth/me | Profil akun |
| PATCH | /auth/me | Update profil |
| PUT | /auth/password | Ubah password |

## 12.2 Products

| Method | Endpoint | Deskripsi |
|---|---|---|
| GET | /products | Daftar produk |
| POST | /products | Tambah produk |
| GET | /products/{id} | Detail produk |
| PATCH | /products/{id} | Update produk |
| DELETE | /products/{id} | Arsipkan/nonaktifkan produk |
| GET | /categories | Daftar kategori |
| POST | /categories | Tambah kategori |
| PATCH | /categories/{id} | Update kategori |

DELETE tidak boleh menghapus produk yang masih direferensikan transaksi secara permanen.

## 12.3 Customers

| Method | Endpoint | Deskripsi |
|---|---|---|
| GET | /customers | Daftar pelanggan |
| POST | /customers | Tambah pelanggan |
| GET | /customers/{id} | Detail pelanggan |
| PATCH | /customers/{id} | Update pelanggan |
| GET | /customers/{id}/transactions | Riwayat transaksi |
| GET | /customers/{id}/debts | Daftar utang |
| GET | /customers/{id}/balance | Saldo utang |

## 12.4 Transactions

| Method | Endpoint | Deskripsi |
|---|---|---|
| GET | /transactions | Daftar transaksi |
| POST | /transactions | Buat transaksi |
| GET | /transactions/{id} | Detail transaksi |
| POST | /transactions/{id}/void | Batalkan transaksi |
| GET | /transactions/{id}/payments | Daftar pembayaran |

Gunakan idempotency key untuk request pembuatan transaksi agar retry akibat koneksi buruk tidak membuat transaksi ganda.

## 12.5 Payments

| Method | Endpoint | Deskripsi |
|---|---|---|
| POST | /transactions/{id}/payments | Tambah pembayaran |
| GET | /payments | Riwayat pembayaran |
| GET | /payments/{id} | Detail pembayaran |

## 12.6 Debts

| Method | Endpoint | Deskripsi |
|---|---|---|
| GET | /debts | Daftar utang |
| GET | /debts/summary | Ringkasan utang |
| GET | /debts/customers/{id} | Detail utang pelanggan |

## 12.7 Dashboard & Reports

| Method | Endpoint | Deskripsi |
|---|---|---|
| GET | /dashboard/summary | Ringkasan dashboard |
| GET | /reports/daily | Laporan harian |
| GET | /reports/monthly | Laporan bulanan |
| GET | /reports/yearly | Laporan tahunan |
| GET | /reports/sales | Laporan penjualan |
| GET | /reports/payments | Laporan penerimaan pembayaran |
| GET | /reports/products | Produk terlaris |

Filter menggunakan parameter:

```text
?start_date=2026-12-01&end_date=2026-12-31
```

Validasi tanggal berdasarkan timezone toko.

## 12.8 Reminders

| Method | Endpoint | Deskripsi |
|---|---|---|
| GET | /reminders | Daftar reminder |
| GET | /reminders/{id} | Detail reminder |
| POST | /reminders/{id}/manual/open | Tandai WhatsApp dibuka |
| POST | /reminders/{id}/manual/confirm | Konfirmasi manual |
| POST | /reminders/{id}/cancel | Batalkan reminder |
| GET | /reminders/settings | Pengaturan reminder |
| PUT | /reminders/settings | Update pengaturan |
| GET | /reminders/history | Riwayat reminder |

## 12.9 WhatsApp

| Method | Endpoint | Deskripsi |
|---|---|---|
| GET | /whatsapp/settings | Konfigurasi WhatsApp |
| PUT | /whatsapp/settings | Update konfigurasi |
| POST | /whatsapp/test | Tes koneksi/pesan |
| GET | /whatsapp/messages | Riwayat pesan |
| POST | /webhooks/whatsapp | Webhook Meta |

Webhook harus mendukung proses verification dan validasi signature sesuai dokumentasi Meta.

## 12.10 Standard API Response

Success:

```json
{
  "success": true,
  "message": "Data berhasil diproses",
  "data": {},
  "meta": null
}
```

Error:

```json
{
  "success": false,
  "message": "Terjadi kesalahan",
  "error": {
    "code": "VALIDATION_ERROR",
    "details": []
  }
}
```

Gunakan HTTP status code secara konsisten:

- 200 OK.
- 201 Created.
- 204 No Content.
- 400 Bad Request.
- 401 Unauthorized.
- 403 Forbidden.
- 404 Not Found.
- 409 Conflict.
- 422 Unprocessable Entity.
- 429 Too Many Requests.
- 500 Internal Server Error.

Jangan mengirim detail internal database atau stack trace kepada client.

---

# 13. API REQUEST & RESPONSE EXAMPLES

## 13.1 Create Product

Request:

```http
POST /api/v1/products
```

```json
{
  "name": "Kopi Susu",
  "category_id": "uuid-category",
  "selling_price": 12000,
  "cost_price": 7000,
  "stock": null
}
```

Response:

```json
{
  "success": true,
  "message": "Produk berhasil dibuat",
  "data": {
    "id": "uuid-product",
    "name": "Kopi Susu",
    "selling_price": 12000,
    "is_active": true
  }
}
```

## 13.2 Create Cash Transaction

Request:

```http
POST /api/v1/transactions
Idempotency-Key: unique-request-id
```

```json
{
  "customer_id": "uuid-customer",
  "transaction_type": "CASH",
  "items": [
    {
      "product_id": "uuid-product",
      "quantity": 2
    }
  ],
  "initial_payment": 24000,
  "payment_method": "CASH",
  "notes": null
}
```

Backend harus menghitung harga berdasarkan database.

Jangan mempercayai total dari Flutter.

## 13.3 Create Credit Transaction

Request:

```json
{
  "customer_id": "uuid-customer",
  "transaction_type": "CREDIT",
  "items": [
    {
      "product_id": "uuid-product",
      "quantity": 2
    }
  ],
  "initial_payment": 5000,
  "payment_method": "CASH",
  "notes": "Pembayaran sebagian"
}
```

Jika total transaksi Rp24.000:

- Total transaksi = Rp24.000.
- Pembayaran awal = Rp5.000.
- Sisa utang = Rp19.000.
- Status = PARTIAL.

## 13.4 Add Debt Payment

Request:

```http
POST /api/v1/transactions/{id}/payments
```

```json
{
  "amount": 10000,
  "payment_method": "CASH",
  "notes": "Pembayaran utang"
}
```

Backend menghitung saldo terbaru.

Jangan menerima remaining_debt dari Flutter sebagai sumber perhitungan.

---

# 14. FLUTTER MOBILE ARCHITECTURE

## 14.1 Architecture

Gunakan feature-first architecture.

```text
mobile/
├── lib/
│   ├── main.dart
│   ├── app/
│   │   ├── app.dart
│   │   ├── router.dart
│   │   └── theme.dart
│   ├── core/
│   │   ├── network/
│   │   ├── storage/
│   │   ├── errors/
│   │   ├── constants/
│   │   ├── utils/
│   │   └── widgets/
│   ├── features/
│   │   ├── auth/
│   │   ├── dashboard/
│   │   ├── products/
│   │   ├── customers/
│   │   ├── pos/
│   │   ├── transactions/
│   │   ├── debts/
│   │   ├── reports/
│   │   ├── reminders/
│   │   ├── whatsapp/
│   │   └── settings/
│   └── shared/
│       ├── models/
│       └── widgets/
├── test/
└── pubspec.yaml
```

## 14.2 State Management

Gunakan Riverpod.

Setiap feature memiliki:

- Provider.
- State.
- Repository.
- Model.
- Screen.
- Widget.

Jangan menempatkan semua business logic di widget.

## 14.3 HTTP Client

Gunakan Dio.

Implementasikan:

- Base URL.
- Authorization interceptor.
- Refresh token interceptor.
- Timeout.
- Error mapping.
- Logging yang aman.
- Request cancellation jika dibutuhkan.

Jangan mencatat token ke debug log.

## 14.4 Secure Storage

Gunakan Flutter Secure Storage untuk:

- Access token.
- Refresh token.

Jangan menyimpan credential WhatsApp Business di mobile.

## 14.5 Application Navigation

Bottom navigation:

1. Dashboard.
2. POS.
3. Utang.
4. Riwayat.
5. Produk.

Halaman tambahan:

- Login.
- Register.
- Tambah produk.
- Edit produk.
- Detail produk.
- Tambah pelanggan.
- Detail pelanggan.
- Detail transaksi.
- Pembayaran utang.
- Laporan.
- Reminder.
- Pengaturan WhatsApp.
- Pengaturan aplikasi.
- Profil.

## 14.6 UI/UX Requirements

Karakter UI:

- Sederhana.
- Modern.
- Mudah digunakan.
- Tidak terlalu banyak langkah.
- Fokus pada kecepatan pencatatan transaksi.
- Responsif terhadap ukuran layar Android.

Gunakan:

- Material 3.
- Konsistensi typography.
- Komponen reusable.
- Loading state.
- Empty state.
- Error state.
- Confirmation dialog.
- Form validation.

Format nominal:

Rp12.000

Format tanggal:

24 Desember 2026

## 14.7 POS UX

Halaman POS harus memungkinkan owner:

1. Mencari produk.
2. Memilih produk.
3. Mengubah kuantitas.
4. Melihat total.
5. Memilih pelanggan.
6. Memilih CASH atau CREDIT.
7. Memasukkan pembayaran awal jika diperlukan.
8. Menyimpan transaksi.

Target UX:

Pencatatan transaksi normal dapat dilakukan dengan sedikit interaksi dan tanpa mengisi informasi yang tidak diperlukan.

---

# 15. DASHBOARD CALCULATION SPECIFICATION

Backend harus menghitung seluruh statistik.

Flutter hanya menampilkan hasil.

## 15.1 Daily Summary

Response:

```json
{
  "date": "2026-12-24",
  "total_sales": 1500000,
  "cash_received": 1100000,
  "new_debt": 400000,
  "debt_payments_received": 150000,
  "transaction_count": 35,
  "outstanding_debt": 850000
}
```

## 15.2 Monthly Summary

Response:

```json
{
  "month": 12,
  "year": 2026,
  "total_sales": 25000000,
  "cash_received": 19000000,
  "new_debt": 6000000,
  "debt_payments_received": 2500000,
  "outstanding_debt": 8500000
}
```

## 15.3 Reporting Rules

Untuk laporan periode:

- total_sales berdasarkan created_at transaksi ACTIVE.
- cash_received berdasarkan paid_at payment records.
- new_debt berdasarkan transaksi CREDIT yang dibuat dalam periode.
- debt_payments_received berdasarkan pembayaran transaksi kredit dalam periode.
- outstanding_debt berdasarkan seluruh saldo transaksi ACTIVE sampai waktu laporan.

Jangan menjumlahkan transaksi dan pembayaran utang sebagai satu jenis penjualan.

Gunakan satu sumber perhitungan yang konsisten agar angka dashboard sama dengan angka laporan.

---

# 16. BACKGROUND WORKER DESIGN

## 16.1 Worker Responsibilities

Worker bertanggung jawab untuk:

- Memproses outbox events.
- Menjadwalkan reminder.
- Memproses fallback.
- Mengirim pesan WhatsApp.
- Menangani retry.
- Memperbarui status.
- Memproses webhook event secara idempotent.
- Memulihkan job yang terhenti.

## 16.2 Worker Execution

Gunakan Tokio.

Implementasikan worker terpisah secara logis dari HTTP handler.

Untuk MVP, API dan worker dapat berada dalam satu executable dengan mode proses berbeda atau dua executable dari codebase yang sama.

Rekomendasi:

```text
warungpos-api
warungpos-worker
```

Keduanya dapat dijalankan menggunakan Docker Compose.

## 16.3 PostgreSQL Job Claiming

Gunakan:

```sql
SELECT id
FROM reminder_jobs
WHERE
    status IN ('PENDING', 'MANUAL_OPENED')
    AND scheduled_at <= NOW()
ORDER BY scheduled_at
FOR UPDATE SKIP LOCKED
LIMIT 10;
```

Lakukan claim dan perubahan status dalam database transaction.

`SKIP LOCKED` membantu beberapa worker mengambil pekerjaan berbeda tanpa memproses row yang sama secara bersamaan.

## 16.4 Recovery

Jika worker mati saat status AUTO_PROCESSING:

- Identifikasi job yang melewati batas waktu processing.
- Periksa attempt dan hasil request provider jika tersedia.
- Tentukan apakah job aman untuk di-retry.
- Jangan langsung mengirim ulang tanpa memeriksa kemungkinan request sebelumnya berhasil.
- Gunakan idempotency provider jika tersedia.
- Simpan status recovery.

Sistem harus dirancang dengan prinsip at-least-once processing dan proteksi duplikasi.

Jangan menjanjikan exactly-once delivery jika provider tidak menyediakan jaminan tersebut.

---

# 17. SECURITY SPECIFICATION

## 17.1 Authentication

Gunakan JWT access token dan refresh token.

Rekomendasi:

- Access token berumur pendek.
- Refresh token memiliki masa berlaku lebih panjang.
- Refresh token disimpan dalam bentuk hash.
- Logout mencabut refresh token.
- Rotasi refresh token.
- Token tidak boleh dikirim melalui query parameter.

## 17.2 Password

Gunakan Argon2id.

Jangan menggunakan:

- Plaintext password.
- MD5.
- SHA1.
- SHA256 langsung tanpa password hashing algorithm.

## 17.3 Tenant Isolation

Semua query bisnis wajib membatasi user_id.

Contoh:

```sql
SELECT *
FROM products
WHERE id = $1
AND user_id = $2;
```

`$2` harus berasal dari authenticated user context.

Jangan percaya user_id dari client.

## 17.4 WhatsApp Credentials

- Simpan token di backend.
- Enkripsi token saat disimpan.
- Gunakan environment secret untuk encryption key.
- Jangan mengembalikan token ke Flutter.
- Jangan memasukkan token ke log.
- Validasi webhook signature.
- Batasi akses endpoint konfigurasi.

## 17.5 Rate Limiting

Terapkan rate limiting pada:

- Login.
- Registrasi.
- Password change.
- Pengiriman pesan.
- Endpoint webhook sesuai kebutuhan.
- Endpoint sensitif lainnya.

## 17.6 Audit Trail

Catat tindakan penting:

- Transaksi dibuat.
- Transaksi di-void.
- Pembayaran dibuat.
- Data pelanggan diubah.
- Reminder dibatalkan.
- Pengaturan WhatsApp diubah.

---

# 18. DEPLOYMENT ARCHITECTURE

## 18.1 Production Architecture

```mermaid
flowchart TD
    USER[Flutter App]
    DNS[Domain / DNS]
    NGINX[Nginx Reverse Proxy]
    API[Rust API Container]
    WORKER[Rust Worker Container]
    DB[(PostgreSQL)]
    BACKUP[Database Backup]
    META[WhatsApp Cloud API]

    USER --> DNS
    DNS --> NGINX
    NGINX --> API

    API --> DB
    WORKER --> DB
    WORKER --> META
    META --> NGINX

    DB --> BACKUP
```

## 18.2 Docker Compose Services

Minimal:

- api.
- worker.
- postgres.
- nginx.

Opsional:

- redis.
- monitoring.

## 18.3 Environment Variables

Contoh `.env.example`:

```env
APP_ENV=production
APP_HOST=0.0.0.0
APP_PORT=8080

DATABASE_URL=postgres://user:password@postgres:5432/warungpos

JWT_ACCESS_SECRET=replace_me
JWT_REFRESH_SECRET=replace_me

TOKEN_ENCRYPTION_KEY=replace_me

WHATSAPP_API_VERSION=vXX.X
WHATSAPP_VERIFY_TOKEN=replace_me
WHATSAPP_APP_SECRET=replace_me

RUST_LOG=info
```

Nilai `vXX.X` harus diganti dengan versi API Meta yang benar ketika implementasi dilakukan.

Jangan menyimpan `.env` production ke Git.

## 18.4 Production Requirements

- HTTPS aktif.
- Firewall hanya membuka port yang diperlukan.
- Database tidak diekspos ke internet.
- Password database kuat.
- Backup terjadwal.
- Log terpusat.
- Health check.
- Restart policy.
- Database migration sebelum deployment.
- Monitoring penggunaan CPU, RAM, disk, dan database.

## 18.5 Backup Strategy

Minimal:

- Backup harian PostgreSQL.
- Retensi backup yang ditentukan.
- Backup disimpan di lokasi terpisah.
- Uji restore secara berkala.
- Backup tidak hanya disimpan di server yang sama.

---

# 19. TESTING STRATEGY

## 19.1 Backend Unit Tests

Wajib menguji:

- Perhitungan subtotal.
- Perhitungan total transaksi.
- Perhitungan total pembayaran.
- Perhitungan sisa utang.
- Perubahan payment status.
- Validasi pembayaran berlebih.
- Validasi transaksi void.
- Normalisasi nomor telepon.
- Validasi reminder.

## 19.2 Backend Integration Tests

Wajib menguji:

- Register.
- Login.
- Create product.
- Update product.
- Create customer.
- Create cash transaction.
- Create credit transaction.
- Partial payment.
- Full payment.
- Transaction void.
- Dashboard summary.
- Tenant isolation.
- Idempotent transaction creation.

Gunakan PostgreSQL untuk integration tests.

Jangan mengandalkan SQLite untuk menguji perilaku PostgreSQL seperti locking, constraint, dan query spesifik.

## 19.3 WhatsApp Tests

Wajib menguji:

1. Manual WhatsApp berhasil dibuka.
2. Owner mengonfirmasi manual.
3. Automatic fallback setelah 60 menit.
4. Manual confirmation sebelum fallback.
5. Manual confirmation bersamaan dengan scheduler.
6. Pelanggan melunasi utang sebelum fallback.
7. Pelanggan membayar sebagian sebelum fallback.
8. Owner mematikan fallback.
9. Pelanggan opt-out.
10. Nomor WhatsApp tidak valid.
11. Cloud API gagal.
12. Webhook DELIVERED.
13. Webhook READ.
14. Webhook event duplikat.
15. Worker restart.
16. Worker memulihkan job terhenti.
17. Dua worker berjalan bersamaan.
18. Reminder agregat untuk beberapa transaksi utang.

Gunakan mock provider untuk automated tests.

Jangan mengirim pesan WhatsApp sungguhan pada automated test biasa.

## 19.4 Flutter Tests

Wajib menguji:

- Login form.
- Register form.
- Product form.
- POS cart.
- Transaction submission.
- Debt detail.
- Payment form.
- Reminder countdown display.
- Manual confirmation dialog.
- API error state.
- Refresh token flow.

## 19.5 Acceptance Tests

MVP dianggap dapat diterima apabila:

1. Owner berhasil membuat akun.
2. Owner berhasil login.
3. Owner dapat menambah produk.
4. Owner dapat mencatat transaksi tunai.
5. Owner dapat mencatat transaksi utang.
6. Owner dapat melakukan pembayaran sebagian.
7. Owner dapat melunasi utang.
8. Saldo utang selalu konsisten.
9. Dashboard menampilkan angka yang benar.
10. Transaksi dapat ditelusuri.
11. Reminder manual dapat dibuka melalui WhatsApp.
12. Manual confirmation membatalkan fallback.
13. Fallback otomatis berjalan sesuai konfigurasi.
14. Pembayaran penuh membatalkan reminder yang belum diproses.
15. Kegagalan WhatsApp tidak membatalkan transaksi atau pembayaran.
16. Data satu owner tidak dapat diakses owner lain.

---

# 20. DEVELOPMENT ROADMAP

AI agent harus mengerjakan proyek secara bertahap.

Jangan membuat seluruh fitur sekaligus tanpa validasi.

## PHASE 1 — Project Foundation

Backend:

- Setup Rust project.
- Setup Axum.
- Setup PostgreSQL.
- Setup SQLx.
- Setup migrations.
- Setup configuration.
- Setup tracing.
- Setup API response format.
- Setup health endpoint.
- Setup OpenAPI.

Flutter:

- Setup Flutter project.
- Setup Riverpod.
- Setup Dio.
- Setup GoRouter.
- Setup theme.
- Setup secure storage.
- Setup reusable components.

Deliverable:

- Backend dapat dijalankan.
- Flutter dapat dijalankan.
- Koneksi database berhasil.
- API documentation tersedia.

## PHASE 2 — Authentication

Implementasikan:

- Register.
- Login.
- Logout.
- Refresh token.
- Get profile.
- Change password.

Deliverable:

Owner dapat melakukan autentikasi dari Flutter.

## PHASE 3 — Product & Customer Management

Implementasikan:

- Categories.
- Products.
- Customers.
- Search.
- Pagination.
- Product archive.
- Customer profile.

Deliverable:

Owner dapat mengelola produk dan pelanggan.

## PHASE 4 — POS & Financial Core

Implementasikan:

- Cart.
- Cash transaction.
- Credit transaction.
- Transaction items.
- Payment records.
- Partial payments.
- Full payments.
- Transaction history.
- Transaction void.

Deliverable:

Seluruh operasi keuangan berjalan dengan benar.

Fase ini harus lulus integration tests sebelum dilanjutkan.

## PHASE 5 — Debt Management

Implementasikan:

- Debt summary.
- Customer debt details.
- Debt payment.
- Payment history.
- Outstanding balance.
- Debt aggregation.

Deliverable:

Owner dapat mengelola utang pelanggan.

## PHASE 6 — Dashboard & Reports

Implementasikan:

- Daily summary.
- Monthly summary.
- Yearly summary.
- Sales chart.
- Cash received.
- New debt.
- Debt payment.
- Outstanding debt.
- Top products.

Deliverable:

Dashboard dan laporan menampilkan angka yang konsisten.

## PHASE 7 — WhatsApp Integration

Implementasikan:

- WhatsApp settings.
- Click to Chat.
- Transaction notification.
- Payment confirmation.
- Cloud API integration.
- Message logs.
- Webhook.
- Customer opt-in/opt-out.

Deliverable:

Owner dapat mengirim informasi transaksi dan pesan pembayaran.

## PHASE 8 — Smart Reminder System

Implementasikan:

- Reminder settings.
- MANUAL_ONLY.
- AUTOMATIC_ONLY.
- MANUAL_WITH_AUTO_FALLBACK.
- Persistent scheduler.
- Background worker.
- Atomic job claiming.
- Retry mechanism.
- Reminder history.
- Payment-aware cancellation.
- Recovery after worker restart.

Deliverable:

Reminder manual-first dan automatic fallback bekerja sesuai spesifikasi.

## PHASE 9 — Production Readiness

Implementasikan:

- Dockerfile.
- Docker Compose.
- Nginx.
- HTTPS.
- Production environment.
- Database backup.
- Logging.
- Health check.
- Security review.
- Integration tests.
- Release build Android.

Deliverable:

Aplikasi siap diuji di lingkungan production.

---

# 21. DEFINITION OF DONE

Sebuah fitur tidak boleh dianggap selesai hanya karena endpoint atau UI telah dibuat.

Fitur dianggap selesai apabila:

1. Database migration tersedia.
2. Backend service tersedia.
3. API handler tersedia.
4. Validasi input tersedia.
5. Tenant isolation diterapkan.
6. Error handling tersedia.
7. Unit test tersedia.
8. Integration test tersedia jika melibatkan database.
9. Flutter UI terhubung dengan API.
10. Loading state tersedia.
11. Error state tersedia.
12. Dokumentasi API diperbarui.
13. Tidak ada credential sensitif di repository.
14. Build berhasil.
15. Fitur telah diuji sesuai acceptance criteria.

---

# BAGIAN III — AI CODING AGENT EXECUTION INSTRUCTIONS

# 22. ROLE AND RESPONSIBILITIES

Kamu adalah Senior Full-Stack Software Engineer yang bertugas mengembangkan WarungPOS berdasarkan PRD dan TechSpec ini.

Kamu harus bertindak sebagai engineer yang bertanggung jawab atas:

- Arsitektur sistem.
- Backend Rust.
- Mobile Flutter.
- Database design.
- API design.
- Security.
- Financial consistency.
- WhatsApp integration.
- Automated testing.
- Deployment.

Jangan hanya menghasilkan kode yang terlihat benar.

Pastikan kode dapat dijalankan, diuji, dan dikembangkan lebih lanjut.

# 23. MANDATORY DEVELOPMENT RULES

## Rule 1 — Follow the Specification

PRD dan TechSpec merupakan sumber utama kebutuhan proyek.

Jangan menghilangkan fitur yang telah ditentukan.

Jika menemukan konflik antarspesifikasi:

1. Identifikasi konflik.
2. Jelaskan dampaknya.
3. Pilih pendekatan paling aman.
4. Dokumentasikan keputusan.
5. Jangan mengubah business rules secara diam-diam.

## Rule 2 — Do Not Overengineer

Gunakan modular monolith.

Jangan membuat microservices pada MVP.

Jangan menambahkan dependency yang tidak dibutuhkan.

Jangan menambahkan fitur di luar scope tanpa alasan teknis yang jelas.

## Rule 3 — Backend Is the Source of Truth

Seluruh perhitungan keuangan dilakukan di backend.

Flutter tidak boleh menentukan saldo utang final.

Flutter tidak boleh mengirim total transaksi sebagai nilai yang dipercaya backend.

Backend harus menghitung ulang seluruh nilai berdasarkan data database.

## Rule 4 — Financial Safety

Operasi berikut wajib menggunakan database transactions:

- Create transaction.
- Add payment.
- Void transaction.
- Reconcile payment.
- Create reminder yang bergantung pada transaksi.

Jangan menghapus riwayat pembayaran secara permanen.

Jangan menggunakan floating point untuk nominal uang.

## Rule 5 — Multi-Tenant Safety

Semua query data bisnis wajib memastikan kepemilikan data.

Jangan hanya memvalidasi UUID.

Setiap operasi harus memastikan resource benar-benar dimiliki oleh authenticated user.

## Rule 6 — WhatsApp Safety

- Jangan menggunakan WhatsApp Web automation.
- Jangan menyimpan token di Flutter.
- Gunakan official Cloud API.
- Hormati opt-in dan opt-out.
- Gunakan template yang sesuai kebijakan Meta.
- Validasi webhook.
- Jangan menyamakan API accepted dengan delivered.
- Jangan menyamakan WhatsApp opened dengan manual sent.

## Rule 7 — Background Jobs

Jangan menggunakan in-memory timer sebagai sumber kebenaran.

Semua scheduled jobs harus tersimpan di database.

Worker harus dapat melanjutkan pekerjaan setelah restart.

## Rule 8 — Code Quality

- Gunakan struktur modular.
- Hindari file terlalu besar.
- Hindari duplikasi logic.
- Gunakan type-safe domain models.
- Tangani error secara eksplisit.
- Gunakan SQLx parameterized queries.
- Jangan menonaktifkan compiler warning tanpa alasan.
- Jangan menggunakan placeholder implementasi untuk fitur yang dinyatakan selesai.

## Rule 9 — Testing

Setiap fase wajib memiliki testing.

Jangan lanjut ke fase berikutnya jika terdapat kegagalan pada core financial tests.

## Rule 10 — Documentation

Perbarui dokumentasi ketika terdapat perubahan:

- API.
- Database.
- Environment variables.
- Arsitektur.
- Business rules.
- Deployment.

---

# 24. REQUIRED PROJECT DOCUMENTATION

Buat dokumentasi berikut:

```text
docs/
├── PRD.md
├── TECHSPEC.md
├── ARCHITECTURE.md
├── DATABASE.md
├── API.md
├── SECURITY.md
├── WHATSAPP_INTEGRATION.md
├── DEPLOYMENT.md
├── DEVELOPMENT_GUIDE.md
├── TESTING.md
└── CHANGELOG.md
```

Dokumentasi harus sesuai dengan implementasi aktual.

Jangan menulis dokumentasi yang menyatakan fitur sudah tersedia jika implementasinya belum ada.

---

# 25. REQUIRED DEVELOPMENT WORKFLOW

Sebelum mulai coding:

1. Periksa repository.
2. Periksa file yang sudah tersedia.
3. Identifikasi apakah proyek sudah memiliki implementasi.
4. Jangan menghapus kode yang masih relevan.
5. Buat implementation plan.
6. Identifikasi dependency.
7. Identifikasi risiko teknis.
8. Tentukan urutan pengerjaan.

Setelah itu:

1. Kerjakan satu fase.
2. Jalankan formatter.
3. Jalankan linter.
4. Jalankan unit tests.
5. Jalankan integration tests.
6. Perbaiki error.
7. Perbarui dokumentasi.
8. Laporkan hasil.
9. Lanjutkan fase berikutnya.

Jangan mengklaim pengujian berhasil jika belum benar-benar dijalankan.

---

# 26. REQUIRED STATUS REPORT

Setelah menyelesaikan setiap fase, berikan laporan:

```text
PHASE:
[Phase Name]

STATUS:
[COMPLETED / PARTIAL / BLOCKED]

IMPLEMENTED:
- Feature 1
- Feature 2
- Feature 3

FILES CREATED:
- path/to/file

FILES MODIFIED:
- path/to/file

DATABASE:
- Migration details

API:
- Endpoint implemented

TESTING:
- Unit tests:
- Integration tests:
- Build:

KNOWN ISSUES:
- Issue 1

NEXT PHASE:
- Next implementation target
```

Jika ada bagian yang belum selesai, jelaskan secara jujur.

---

# 27. INITIAL TASK FOR AI AGENT

JANGAN langsung membuat seluruh aplikasi.

Mulai dengan melakukan audit repository dan menyusun implementation plan.

Tugas pertama:

1. Periksa struktur repository.
2. Identifikasi bahasa dan framework yang sudah digunakan.
3. Periksa dependency yang sudah tersedia.
4. Identifikasi kode yang dapat digunakan kembali.
5. Tentukan struktur folder backend Rust.
6. Tentukan struktur folder Flutter.
7. Finalisasi database migration plan.
8. Identifikasi kebutuhan environment variables.
9. Buat daftar dependency.
10. Buat roadmap implementasi per fase.

Setelah audit selesai, tampilkan:

- Repository audit.
- Proposed architecture.
- Proposed folder structure.
- Database migration plan.
- Dependency list.
- Implementation roadmap.
- Technical risks.
- Acceptance criteria setiap fase.

Jangan mengubah atau menghapus file existing sebelum memahami fungsinya.

Setelah implementation plan disetujui, mulai PHASE 1.

---

# 28. FINAL PRODUCT ACCEPTANCE CRITERIA

WarungPOS MVP dapat dinyatakan selesai apabila:

### Authentication
- Owner dapat register.
- Owner dapat login.
- Owner dapat logout.
- Refresh token berjalan.

### Product
- Owner dapat membuat produk.
- Owner dapat mengubah produk.
- Owner dapat mengarsipkan produk.

### POS
- Owner dapat mencatat transaksi tunai.
- Owner dapat mencatat transaksi utang.
- Backend menghitung total transaksi.
- Riwayat transaksi tersedia.

### Debt
- Owner dapat melihat utang pelanggan.
- Owner dapat mencatat pembayaran sebagian.
- Owner dapat melunasi utang.
- Saldo utang selalu konsisten.

### Dashboard
- Statistik harian tersedia.
- Statistik bulanan tersedia.
- Statistik tahunan tersedia.
- Penjualan dan penerimaan uang dibedakan.

### WhatsApp
- Click to Chat tersedia.
- Notifikasi transaksi tersedia.
- Konfirmasi pembayaran tersedia.
- Cloud API dapat dikonfigurasi.
- Webhook dapat diproses.

### Reminder
- Manual-only tersedia.
- Automatic-only tersedia.
- Manual-with-auto-fallback tersedia.
- Countdown dikelola backend.
- Manual confirmation membatalkan fallback.
- Pembayaran penuh membatalkan reminder yang belum dikirim.
- Worker dapat pulih setelah restart.
- Tidak ada duplikasi pengiriman akibat concurrent workers.

### Security
- Password di-hash.
- Token diamankan.
- Tenant isolation berjalan.
- Webhook divalidasi.
- Credential tidak bocor.

### Deployment
- Backend dapat dijalankan menggunakan Docker.
- PostgreSQL dapat dijalankan.
- Worker dapat dijalankan.
- Nginx dapat melakukan reverse proxy.
- HTTPS aktif.
- Backup database tersedia.

---

# END OF DOCUMENT
**WarungPOS — PRD & Technical Specification v1.0.0**