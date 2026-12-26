# WarungPOS — Architecture

## Modular Monolith Backend
```text
backend/src/
├── bin/
│   ├── warungpos-api.rs       # HTTP REST API server
│   └── warungpos-worker.rs    # Persistent PostgreSQL background worker
├── config/mod.rs              # Environment configuration & validation
├── infrastructure/            # database, logging, error, response, security, phone
├── middleware/                # auth (JWT extractor), rate_limit (governor)
├── modules/                   # auth, products, customers, transactions, payments, debts, reports, reminders, whatsapp
├── jobs/                      # scheduler, reminder_worker, message_worker
├── routes/mod.rs              # Axum router + OpenAPI/Swagger UI
└── state.rs                   # Shared AppState (PgPool, AppConfig, WhatsAppProvider, limiters)
```

Setiap modul memisahkan tanggung jawab `handler -> service -> (domain / repository) -> dto`. Database model tidak diekspos langsung ke client.

## Feature-First Flutter Mobile
```text
mobile/lib/
├── main.dart
├── app/       # app.dart, router.dart (5-tab StatefulShellRoute), theme.dart (Material 3)
├── core/      # constants, errors, network (DioClient), storage (SecureTokenStorage), utils, widgets
└── features/  # auth, customers, debts, pos, products, reminders, reports, settings, transactions, whatsapp
```

## Prinsip Utama
- Backend adalah single source of truth seluruh perhitungan nominal (`BIGINT` Rupiah, checked integer arithmetic).
- Semua operasi finansial atomic di dalam PostgreSQL transaction.
- WhatsApp tidak pernah dipanggil di dalam database transaction; menggunakan tabel `outbox_events` dan `reminder_jobs`.
- Semua query bisnis difilter dengan `user_id` dari JWT claims.
