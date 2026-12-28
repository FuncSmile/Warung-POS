#!/usr/bin/env python3
"""Seed data demo lengkap untuk WarungPOS (backend Docker lokal).

Pemakaian:
    python3 infra/scripts/seed_demo.py            # buat data demo
    python3 infra/scripts/seed_demo.py --reset    # hapus data demo lalu buat ulang

Akun demo:
    email    : demo@warungpos.local
    password : password123

Script memanggil REST API lokal (default http://127.0.0.1:8081/api/v1) agar
aturan bisnis backend tetap berlaku, lalu memakai `docker exec` ke container
Postgres untuk reset data demo, backdate transaksi/pembayaran (agar grafik
laporan terisi), dan menambah beberapa log WhatsApp simulasi.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import urllib.error
import urllib.request
import uuid
from datetime import datetime, timedelta, timezone

API_BASE = os.environ.get("API_BASE_URL", "http://127.0.0.1:8081/api/v1").rstrip("/")
PG_CONTAINER = os.environ.get("POSTGRES_CONTAINER", "warungpos-postgres")
PG_USER = os.environ.get("POSTGRES_USER", "warungpos")
PG_DB = os.environ.get("POSTGRES_DB", "warungpos")

DEMO_EMAIL = "demo@warungpos.local"
DEMO_PASSWORD = "password123"
DEMO_NAME = "Budi Santoso"
DEMO_SHOP = "Warung Kopi Budi"


def http_json(method: str, path: str, body=None, token=None, extra_headers=None):
    url = f"{API_BASE}{path}"
    data = None
    headers = {"Accept": "application/json"}
    if body is not None:
        data = json.dumps(body).encode("utf-8")
        headers["Content-Type"] = "application/json"
    if token:
        headers["Authorization"] = f"Bearer {token}"
    if extra_headers:
        headers.update(extra_headers)

    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=30) as resp:
            raw = resp.read().decode("utf-8")
            return resp.status, json.loads(raw) if raw else None
    except urllib.error.HTTPError as e:
        raw = e.read().decode("utf-8")
        try:
            payload = json.loads(raw)
        except json.JSONDecodeError:
            payload = {"raw": raw}
        raise ApiError(e.code, payload) from None


class ApiError(Exception):
    def __init__(self, status: int, payload):
        self.status = status
        self.payload = payload
        super().__init__(f"HTTP {status}: {payload}")


def api(method: str, path: str, body=None, token=None, extra_headers=None):
    status, payload = http_json(method, path, body, token, extra_headers)
    if not payload or not payload.get("success"):
        raise ApiError(status, payload)
    return payload.get("data")


def psql(sql: str):
    cmd = [
        "docker", "exec", "-i", PG_CONTAINER,
        "psql", "-U", PG_USER, "-d", PG_DB,
        "-v", "ON_ERROR_STOP=1", "-q", "-t", "-A",
    ]
    res = subprocess.run(cmd, input=sql, text=True, capture_output=True)
    if res.returncode != 0:
        raise RuntimeError(f"psql gagal:\n{res.stderr}\nSQL:\n{sql}")
    return res.stdout.strip()


def reset_demo_user():
    uid = psql(
        f"SELECT id FROM users WHERE email = '{DEMO_EMAIL}';"
    )
    if not uid:
        print("Reset: akun demo belum ada, lanjut membuat baru.")
        return
    print(f"Reset: menghapus seluruh data akun demo ({DEMO_EMAIL})...")
    sql = f"""
    BEGIN;
    DELETE FROM reminder_job_attempts WHERE reminder_job_id IN (SELECT id FROM reminder_jobs WHERE user_id = '{uid}');
    DELETE FROM reminder_job_transactions WHERE reminder_job_id IN (SELECT id FROM reminder_jobs WHERE user_id = '{uid}');
    DELETE FROM whatsapp_message_logs WHERE user_id = '{uid}';
    DELETE FROM transaction_payment_adjustments WHERE user_id = '{uid}';
    DELETE FROM transaction_payments WHERE user_id = '{uid}';
    DELETE FROM transaction_items WHERE transaction_id IN (SELECT id FROM transactions WHERE user_id = '{uid}');
    DELETE FROM transactions WHERE user_id = '{uid}';
    DELETE FROM reminder_jobs WHERE user_id = '{uid}';
    DELETE FROM reminder_settings WHERE user_id = '{uid}';
    DELETE FROM whatsapp_settings WHERE user_id = '{uid}';
    DELETE FROM products WHERE user_id = '{uid}';
    DELETE FROM categories WHERE user_id = '{uid}';
    DELETE FROM customers WHERE user_id = '{uid}';
    DELETE FROM outbox_events WHERE user_id = '{uid}';
    DELETE FROM audit_logs WHERE user_id = '{uid}';
    DELETE FROM idempotency_keys WHERE user_id = '{uid}';
    DELETE FROM refresh_tokens WHERE user_id = '{uid}';
    DELETE FROM shops WHERE user_id = '{uid}';
    DELETE FROM users WHERE id = '{uid}';
    COMMIT;
    """
    psql(sql)


def register_or_login():
    try:
        data = api("POST", "/auth/register", {
            "name": DEMO_NAME,
            "shop_name": DEMO_SHOP,
            "email": DEMO_EMAIL,
            "password": DEMO_PASSWORD,
        })
        print(f"Akun demo dibuat: {DEMO_EMAIL} / {DEMO_PASSWORD}")
    except ApiError as e:
        if e.status != 409:
            raise
        data = api("POST", "/auth/login", {
            "email": DEMO_EMAIL,
            "password": DEMO_PASSWORD,
        })
        print(f"Akun demo sudah ada, login ulang: {DEMO_EMAIL}")
    return data["tokens"]["access_token"], data["user"]["id"]


def ensure_categories(token, names):
    existing = api("GET", "/categories", token=token) or []
    by_name = {c["name"]: c["id"] for c in existing}
    result = {}
    for name in names:
        if name in by_name:
            result[name] = by_name[name]
            continue
        created = api("POST", "/categories", {"name": name}, token=token)
        result[name] = created["id"]
    return result


def create_products(token, categories):
    products = [
        # name, category, selling_price, cost_price, stock
        ("Kopi Hitam Tubruk", "Kopi", 8000, 3000, 80),
        ("Kopi Susu Gula Aren", "Kopi", 18000, 7000, 60),
        ("Americano", "Kopi", 15000, 5000, 50),
        ("Cappuccino", "Kopi", 20000, 8000, 40),
        ("Kopi Sachet", "Kopi", 4000, 2500, 150),
        ("Es Teh Manis", "Non-Kopi", 6000, 1500, 120),
        ("Teh Botol", "Non-Kopi", 7000, 4500, 60),
        ("Es Jeruk", "Non-Kopi", 10000, 4000, 60),
        ("Air Mineral 600ml", "Non-Kopi", 4000, 2000, 100),
        ("Indomie Goreng", "Makanan Ringan", 12000, 7500, 50),
        ("Roti Bakar Coklat", "Makanan Ringan", 15000, 6500, 40),
        ("Pisang Goreng", "Makanan Ringan", 10000, 4000, 40),
        ("Rokok Surya 12", "Rokok", 27000, 24000, 48),
        ("Rokok Sampoerna Mild 16", "Rokok", 32000, 29000, 40),
        ("Sabun Mandi", "Kebutuhan Rumah", 5000, 3500, 30),
        ("Detergen Sachet", "Kebutuhan Rumah", 3000, 2000, 20),
        ("Roti Bakar Keju", "Makanan Ringan", 17000, 8000, 0),
        ("Kopi Dalgona", "Kopi", 22000, 9000, 10),
    ]
    by_name = {}
    for name, cat, sell, cost, stock in products:
        created = api("POST", "/products", {
            "name": name,
            "category_id": categories[cat],
            "selling_price": sell,
            "cost_price": cost,
            "stock": stock,
        }, token=token)
        by_name[name] = created["id"]
    # Satu produk diarsipkan agar daftar produk punya variasi status.
    api("PATCH", f"/products/{by_name['Kopi Dalgona']}", {
        "is_active": False,
    }, token=token)
    return by_name


def create_customers(token):
    customers = [
        # name, phone, opt_in
        ("Andi Wijaya", "081234567801", True),
        ("Siti Rahmawati", "081234567802", True),
        ("Rudi Hartono", "081234567803", False),
        ("Dewi Lestari", "081234567804", True),
        ("Joko Susilo", "081234567805", True),
        ("Maya Sari", "081234567806", False),
    ]
    by_name = {}
    for name, phone, opt_in in customers:
        body = {
            "name": name,
            "phone": phone,
            "whatsapp_phone": phone,
            "whatsapp_opt_in": opt_in,
        }
        if opt_in:
            body["whatsapp_opt_in_source"] = "manual"
        created = api("POST", "/customers", body, token=token)
        by_name[name] = created["id"]
    return by_name


def as_items(products, spec):
    return [{"product_id": products[name], "quantity": qty} for name, qty in spec]


def create_transactions(token, products, customers):
    """Mengembalikan daftar (tx_id, days_ago, tx_resp) dan daftar payment backdate."""
    # key, customer, type, items, initial_payment, method, notes, days_ago
    tx_specs = [
        # --- Transaksi hari ini (dashboard langsung terisi) ---
        ("today_cash_1", None, "CASH",
         [("Kopi Susu Gula Aren", 2), ("Roti Bakar Coklat", 1)],
         60000, "CASH", "Pesanan pelanggan tetap", 0),
        ("today_cash_2", None, "CASH",
         [("Kopi Hitam Tubruk", 1), ("Indomie Goreng", 2), ("Es Teh Manis", 1)],
         50000, "CASH", "Makan siang", 0),
        ("today_qris", "Maya Sari", "CASH",
         [("Cappuccino", 1), ("Americano", 1), ("Pisang Goreng", 2)],
         55000, "QRIS", "Pembayaran QRIS", 0),
        ("today_credit_andi", "Andi Wijaya", "CREDIT",
         [("Kopi Susu Gula Aren", 3), ("Rokok Surya 12", 2)],
         30000, "CASH", "Bon mingguan, bayar sebagian", 0),
        ("today_credit_siti", "Siti Rahmawati", "CREDIT",
         [("Kopi Sachet", 5), ("Air Mineral 600ml", 2)],
         0, "CASH", "Belum bayar", 0),
        ("today_credit_rudi", "Rudi Hartono", "CREDIT",
         [("Teh Botol", 2), ("Roti Bakar Coklat", 1), ("Pisang Goreng", 1)],
         0, "CASH", "Utang pelanggan", 0),
        ("today_void", None, "CASH",
         [("Rokok Sampoerna Mild 16", 1), ("Air Mineral 600ml", 1)],
         40000, "CASH", "Akan dibatalkan (salah input)", 0),
        # --- Transaksi historis (untuk grafik laporan) ---
        ("hist_cash_day1", None, "CASH",
         [("Kopi Hitam Tubruk", 1), ("Kopi Susu Gula Aren", 1),
          ("Kopi Sachet", 4), ("Es Teh Manis", 1)],
         50000, "CASH", "Ramai pagi", 1),
        ("hist_credit_dewi_day2", "Dewi Lestari", "CREDIT",
         [("Kopi Hitam Tubruk", 4), ("Roti Bakar Coklat", 2)],
         20000, "CASH", "Bon arisan", 2),
        ("hist_credit_joko_day3", "Joko Susilo", "CREDIT",
         [("Kopi Sachet", 10), ("Indomie Goreng", 2)],
         0, "CASH", "Bon warung", 3),
        ("hist_cash_day4", None, "CASH",
         [("Kopi Hitam Tubruk", 1), ("Es Jeruk", 1), ("Indomie Goreng", 1)],
         30000, "CASH", None, 4),
        ("hist_credit_andi_day5", "Andi Wijaya", "CREDIT",
         [("Rokok Sampoerna Mild 16", 2), ("Kopi Susu Gula Aren", 1)],
         0, "CASH", "Bon rokok", 5),
        ("hist_cash_day6", None, "CASH",
         [("Kopi Susu Gula Aren", 3), ("Pisang Goreng", 3)],
         100000, "CASH", "Pesanan kantor", 6),
        ("hist_credit_siti_day8", "Siti Rahmawati", "CREDIT",
         [("Kopi Hitam Tubruk", 2), ("Teh Botol", 1), ("Es Jeruk", 1)],
         3000, "CASH", "Utang sudah dilunasi", 8),
        ("hist_cash_day10", None, "CASH",
         [("Sabun Mandi", 2), ("Detergen Sachet", 2)],
         16000, "CASH", None, 10),
        ("hist_cash_day12", None, "CASH",
         [("Americano", 2), ("Cappuccino", 2)],
         70000, "BANK_TRANSFER", "Transfer bank", 12),
        ("hist_credit_dewi_day15", "Dewi Lestari", "CREDIT",
         [("Rokok Surya 12", 1), ("Es Teh Manis", 2)],
         0, "CASH", None, 15),
    ]

    tx_results = {}
    payment_backdates = []  # (payment_id, days_ago)

    for key, customer_name, tx_type, item_spec, initial, method, notes, days_ago in tx_specs:
        body = {
            "customer_id": customers[customer_name] if customer_name else None,
            "transaction_type": tx_type,
            "items": as_items(products, item_spec),
            "initial_payment": initial,
            "payment_method": method,
        }
        if notes:
            body["notes"] = notes
        headers = {"Idempotency-Key": f"seed-{key}-{uuid.uuid4()}"}
        detail = api("POST", "/transactions", body, token=token, extra_headers=headers)
        tx_results[key] = (detail["id"], days_ago)
        # Semua payment awal (jika ada) ikut tanggal transaksi.
        if days_ago > 0:
            for p in detail.get("payments") or []:
                payment_backdates.append((p["id"], days_ago))

    # Void transaksi hari ini supaya ada contoh status VOIDED.
    void_id, _ = tx_results["today_void"]
    api("POST", f"/transactions/{void_id}/void",
        {"reason": "Salah input produk"}, token=token)

    # Pembayaran tambahan (cicilan) untuk transaksi kredit historis.
    extra_payments = [
        # key transaksi, amount, method, notes, days_ago
        ("hist_credit_dewi_day2", 20000, "CASH", "Cicilan pertama", 1),
        ("hist_credit_joko_day3", 34000, "CASH", "Cicilan sebagian", 2),
        ("hist_credit_andi_day5", 50000, "BANK_TRANSFER", "Cicilan transfer", 3),
        ("hist_credit_siti_day8", 30000, "CASH", "Pelunasan", 4),
        ("hist_credit_dewi_day15", 20000, "CASH", "Cicilan", 10),
    ]
    for key, amount, method, notes, days_ago in extra_payments:
        tx_id, _ = tx_results[key]
        res = api("POST", f"/transactions/{tx_id}/payments", {
            "amount": amount,
            "payment_method": method,
            "notes": notes,
        }, token=token, extra_headers={"Idempotency-Key": f"seed-pay-{key}-{uuid.uuid4()}"})
        payment_backdates.append((res["payment"]["id"], days_ago))

    return tx_results, payment_backdates


def apply_reminder_actions(token):
    """Buat variasi status reminder: MANUAL_SENT, MANUAL_OPENED, CANCELLED, PENDING."""
    data = api("GET", "/reminders?per_page=100", token=token) or []
    by_customer = {}
    for r in data:
        by_customer.setdefault(r["customer_name"], []).append(r)

    def first(customer):
        items = by_customer.get(customer) or []
        return items[0] if items else None

    # Andi: buka WA lalu konfirmasi kirim manual -> MANUAL_SENT (+ log pesan)
    r = first("Andi Wijaya")
    if r:
        api("POST", f"/reminders/{r['id']}/manual/open", token=token)
        api("POST", f"/reminders/{r['id']}/manual/confirm", token=token)
        print("Reminder Andi Wijaya -> MANUAL_SENT")

    # Siti: biarkan PENDING (tidak diapa-apakan)
    # Joko: hanya buka link WA -> MANUAL_OPENED
    r = first("Joko Susilo")
    if r:
        api("POST", f"/reminders/{r['id']}/manual/open", token=token)
        print("Reminder Joko Susilo -> MANUAL_OPENED")

    # Rudi: buka lalu batalkan -> CANCELLED
    r = first("Rudi Hartono")
    if r:
        api("POST", f"/reminders/{r['id']}/manual/open", token=token)
        api("POST", f"/reminders/{r['id']}/cancel", token=token)
        print("Reminder Rudi Hartono -> CANCELLED")


def backdate_transactions(tx_results, payment_backdates):
    statements = ["BEGIN;"]
    for tx_id, days_ago in tx_results.values():
        if days_ago > 0:
            statements.append(
                f"UPDATE transactions SET created_at = NOW() - INTERVAL '{days_ago} days' - INTERVAL '3 hours', "
                f"updated_at = NOW() - INTERVAL '{days_ago} days' - INTERVAL '3 hours' WHERE id = '{tx_id}';"
            )
    for payment_id, days_ago in payment_backdates:
        statements.append(
            f"UPDATE transaction_payments SET paid_at = NOW() - INTERVAL '{days_ago} days' - INTERVAL '2 hours', "
            f"created_at = NOW() - INTERVAL '{days_ago} days' - INTERVAL '2 hours' WHERE id = '{payment_id}';"
        )
    statements.append("COMMIT;")
    psql("\n".join(statements))
    print(f"Backdate {sum(1 for _, d in tx_results.values() if d > 0)} transaksi & {len(payment_backdates)} pembayaran.")


def seed_whatsapp_logs(user_id):
    """Tambahkan beberapa log pesan simulasi agar layar WhatsApp Messages terisi."""
    rows = [
        (user_id, "081234567802", "TRANSACTION_CREATED", "CLOUD_API",
         "DEBT_REMINDER", "Halo Siti Rahmawati, ini pengingat utang Anda di Warung Kopi Budi.",
         "DELIVERED", None, 2),
        (user_id, "081234567805", "PAYMENT_RECORDED", "FONNTE",
         "PAYMENT_RECEIPT", "Pembayaran cicilan Anda telah kami terima. Terima kasih.",
         "READ", None, 1),
        (user_id, "081234567803", "DEBT_REMINDER", "CLOUD_API",
         "DEBT_REMINDER", "Halo Rudi Hartono, mohon konfirmasi pembayaran utang Anda.",
         "FAILED", "Nomor tidak terdaftar di WhatsApp", 0),
    ]
    statements = ["BEGIN;"]
    for uid, phone, msg_type, method, template, content, status, err, days_ago in rows:
        err_sql = "NULL" if err is None else "'" + err.replace("'", "''") + "'"
        content_sql = content.replace("'", "''")
        statements.append(
            "INSERT INTO whatsapp_message_logs "
            "(id, user_id, recipient_phone, message_type, delivery_method, template_name, "
            "message_content, status, error_message, created_at, updated_at) VALUES "
            f"('{uuid.uuid4()}', '{uid}', '{phone}', '{msg_type}', '{method}', "
            f"'{template}', '{content_sql}', '{status}', {err_sql}, "
            f"NOW() - INTERVAL '{days_ago} days' - INTERVAL '1 hour', "
            f"NOW() - INTERVAL '{days_ago} days' - INTERVAL '1 hour');"
        )
    statements.append("COMMIT;")
    psql("\n".join(statements))


def main():
    global API_BASE
    parser = argparse.ArgumentParser(description="Seed data demo WarungPOS lokal")
    parser.add_argument("--reset", action="store_true",
                        help="hapus data akun demo lalu buat ulang dari nol")
    parser.add_argument("--base-url", default=API_BASE,
                        help=f"base URL API (default: {API_BASE})")
    args = parser.parse_args()

    API_BASE = args.base_url.rstrip("/")

    print(f"Target API: {API_BASE}")
    try:
        api("GET", "/app/version")
    except Exception as e:
        print(f"Backend tidak bisa dihubungi: {e}")
        print("Pastikan Docker stack sudah jalan: "
              "docker compose -f infra/docker-compose.yml --env-file infra/.env up -d")
        sys.exit(1)

    if args.reset:
        reset_demo_user()

    token, user_id = register_or_login()

    # Update profil usaha supaya semua kolom terisi.
    api("PATCH", "/auth/me", {
        "name": DEMO_NAME,
        "shop_name": DEMO_SHOP,
        "shop_phone": "081234567890",
        "shop_address": "Jl. Merdeka No. 12, Bandung",
        "timezone": "Asia/Jakarta",
    }, token=token)

    existing_products = api("GET", "/products?per_page=100", token=token) or []
    if existing_products:
        print("Data demo sudah ada (produk ditemukan). Gunakan --reset untuk membuat ulang.")
        print(f"Login: {DEMO_EMAIL} / {DEMO_PASSWORD}")
        return

    # WhatsApp settings: tampil CONNECTED dengan token dummy (tidak dipakai kirim nyata).
    api("PUT", "/whatsapp/settings", {
        "provider": "FONNTE",
        "is_enabled": True,
        "access_token": "demo-fonnte-device-token",
        "notify_on_transaction": False,
        "notify_on_payment": False,
    }, token=token)

    # Reminder settings: manual-only supaya worker tidak mengirim pesan nyata.
    api("PUT", "/reminders/settings", {
        "is_enabled": True,
        "delivery_mode": "MANUAL_ONLY",
        "fallback_enabled": False,
        "fallback_delay_minutes": 60,
        "reminder_template": (
            "Halo {nama}, ini pengingat utang Anda di {usaha}. "
            "Sisa utang: {sisa_utang}. Terima kasih."
        ),
    }, token=token)

    print("Membuat kategori...")
    categories = ensure_categories(token, [
        "Kopi", "Non-Kopi", "Makanan Ringan", "Rokok", "Kebutuhan Rumah",
    ])

    print("Membuat produk...")
    products = create_products(token, categories)

    print("Membuat pelanggan...")
    customers = create_customers(token)

    print("Membuat transaksi & pembayaran...")
    tx_results, payment_backdates = create_transactions(token, products, customers)

    print("Mengatur variasi status reminder...")
    apply_reminder_actions(token)

    try:
        backdate_transactions(tx_results, payment_backdates)
        seed_whatsapp_logs(user_id)
    except Exception as e:
        print(f"PERINGATAN: gagal backdate/log via Docker: {e}")
        print("Data utama tetap tersimpan, hanya grafik historis/log WA yang tidak terisi.")

    print("")
    print("=== SELESAI: DATA DEMO SIAP ===")
    print(f"Email    : {DEMO_EMAIL}")
    print(f"Password : {DEMO_PASSWORD}")
    print(f"Toko     : {DEMO_SHOP}")
    print(f"Jumlah produk   : {len(products)} (1 arsip, 1 stok habis)")
    print(f"Jumlah pelanggan: {len(customers)}")
    print(f"Jumlah transaksi: {len(tx_results)} (termasuk 1 voided)")
    print("")
    print("Jalankan aplikasi ke backend lokal:")
    print("  Chrome  : flutter run -d chrome --dart-define=API_BASE_URL=http://127.0.0.1:8081/api/v1")
    print("  Emulator: flutter run -d <id> --dart-define=API_BASE_URL=http://10.0.2.2:8081/api/v1")
    print("  HP USB  : adb reverse tcp:8081 tcp:8081 && "
          "flutter run -d <id> --dart-define=API_BASE_URL=http://127.0.0.1:8081/api/v1")


if __name__ == "__main__":
    try:
        main()
    except ApiError as e:
        print(f"\nGagal memanggil API: {e}")
        sys.exit(1)
