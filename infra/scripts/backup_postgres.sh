#!/bin/sh
set -eu

# Daily PostgreSQL backup with configurable retention (default 14 days).
BACKUP_DIR="${BACKUP_DIR:-./infra/backups}"
CONTAINER="${POSTGRES_CONTAINER:-warungpos-postgres}"
DB_USER="${POSTGRES_USER:-warungpos}"
DB_NAME="${POSTGRES_DB:-warungpos}"
RETENTION_DAYS="${BACKUP_RETENTION_DAYS:-14}"
TIMESTAMP="$(date -u +%Y%m%dT%H%M%SZ)"
OUT_FILE="${BACKUP_DIR}/${DB_NAME}_${TIMESTAMP}.sql.gz"

mkdir -p "$BACKUP_DIR"

echo "[backup] Creating PostgreSQL backup -> ${OUT_FILE}"
docker exec "$CONTAINER" pg_dump -U "$DB_USER" -d "$DB_NAME" --clean --if-exists | gzip > "$OUT_FILE"

echo "[backup] Pruning backups older than ${RETENTION_DAYS} days"
find "$BACKUP_DIR" -name "${DB_NAME}_*.sql.gz" -type f -mtime +"$RETENTION_DAYS" -delete

echo "[backup] Done. Reminder: sync ${OUT_FILE} to off-site storage."
