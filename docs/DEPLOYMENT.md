# WarungPOS — Deployment Guide

## 1. Persiapan Environment
Salin `backend/.env.example` menjadi `.env` di root repository dan isi semua secret production secara kuat (minimal 32 karakter):
- `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB`
- `JWT_ACCESS_SECRET`, `JWT_REFRESH_SECRET`
- `TOKEN_ENCRYPTION_KEY` (64 karakter hex / 32 byte acak)
- `WHATSAPP_API_VERSION`, `WHATSAPP_VERIFY_TOKEN`, `WHATSAPP_APP_SECRET`

## 2. Sertifikat TLS
Untuk production, letakkan sertifikat Let's Encrypt di `infra/nginx/certs/live/warungpos/{fullchain.pem,privkey.pem}`.
Untuk pengujian lokal:
```bash
./infra/scripts/generate_dev_certs.sh localhost
```

## 3. Menjalankan Stack Docker Compose
```bash
docker compose -f infra/docker-compose.yml --env-file .env up -d --build
```
Service yang berjalan: `postgres` (jaringan internal saja), `api`, `worker`, `nginx` (port 80 & 443).
Migrasi database dijalankan otomatis saat startup `api` & `worker`.

## 4. Backup & Restore PostgreSQL
```bash
# Backup harian (default retensi 14 hari)
./infra/scripts/backup_postgres.sh

# Restore
./infra/scripts/restore_postgres.sh infra/backups/warungpos_YYYYMMDDTHHMMSSZ.sql.gz
```
Disarankan menjadwalkan `backup_postgres.sh` melalui cron harian dan menyinkronkan file backup ke lokasi off-site.

## 5. Build Release Android
```bash
cd mobile
flutter build apk --release --dart-define=API_BASE_URL=https://api.domain-anda.com/api/v1
```
Output APK berada di `mobile/build/app/outputs/flutter-apk/app-release.apk`.

## 6. Rilis Update APK Tanpa Google Play (In-App Update Checker)
1. **Gunakan 1 release keystore (`.jks`) permanen** untuk semua build agar Android mengizinkan instal timpa tanpa konflik tanda tangan.
2. **Cara Otomatis (1 Perintah — Tanpa Edit `.env` / Restart Backend):**
   ```bash
   # Auto bump patch version & build number
   ./infra/scripts/release_apk.sh

   # Atau tentukan versi & catatan rilis (opsional --force untuk wajib update)
   ./infra/scripts/release_apk.sh 1.1.0 "Perbaikan bug dan fitur baru"
   ./infra/scripts/release_apk.sh 1.2.0 "Update wajib" --force
   ```
   Skrip otomatis menaikkan `version:` di `mobile/pubspec.yaml`, menjalankan `flutter build apk --release`, menyalin APK ke `backend/releases/warungpos-v<versi>.apk`, dan menulis `backend/releases/latest.json` secara atomic. Endpoint `GET /api/v1/app/version` membaca `releases/latest.json` secara langsung tanpa restart backend.
3. **Fallback Manual (jika `releases/latest.json` tidak ada):**
   Backend akan memakai variabel `MOBILE_*` di `backend/.env` (`MOBILE_LATEST_VERSION`, `MOBILE_LATEST_BUILD_NUMBER`, `MOBILE_MIN_SUPPORTED_BUILD_NUMBER`, `MOBILE_FORCE_UPDATE`, `MOBILE_APK_DOWNLOAD_URL`, `MOBILE_RELEASE_NOTES`). Beri tanda kutip ganda pada `MOBILE_RELEASE_NOTES` jika berisi spasi.
   - Jika `currentBuild < min_supported_build_number` (atau `force_update=true`), aplikasi menampilkan dialog **Wajib Update Aplikasi** (tanpa tombol Nanti).
   - Jika `currentBuild < latest_build_number`, aplikasi menampilkan dialog **Update Tersedia** dengan tombol **Nanti** & **Update Sekarang**.
   - Jika `download_url` kosong, aplikasi tidak akan memunculkan popup update (aman dari lockout).
