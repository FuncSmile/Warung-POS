# WarungPOS — Development Guide

## Database Dev Lokal (`dev_postgres`)
Pengembangan lokal menggunakan container `dev_postgres` yang sudah berjalan:
- **Host / Port**: `127.0.0.1:5432`
- **Username / Password**: `devuser` / `devpassword`
- **Database**: `warungpos` (utama dev), `warungpos_test` (integration tests), atau `devdb` sesuai kebutuhan.

Jika database `warungpos` / `warungpos_test` belum ada:
```bash
docker exec dev_postgres psql -U devuser -d devdb -c "CREATE DATABASE warungpos OWNER devuser;"
docker exec dev_postgres psql -U devuser -d devdb -c "CREATE DATABASE warungpos_test OWNER devuser;"
```

## Menjalankan Backend
```bash
cd backend
cp .env.example .env
cargo run --bin warungpos-api
# Di terminal lain:
cargo run --bin warungpos-worker
```
Swagger UI tersedia di `http://localhost:8080/swagger-ui`.

## Menjalankan Mobile Flutter
```bash
cd mobile
flutter pub get
flutter run --dart-define=API_BASE_URL=http://10.0.2.2:8080/api/v1
```
(Sesuaikan port `API_BASE_URL` dengan `APP_PORT` backend Anda.)
