#!/bin/sh
set -eu

if [ $# -lt 1 ]; then
    echo "Usage: $0 <path-to-backup.sql.gz>"
    exit 1
fi

BACKUP_FILE="$1"
CONTAINER="${POSTGRES_CONTAINER:-warungpos-postgres}"
DB_USER="${POSTGRES_USER:-warungpos}"
DB_NAME="${POSTGRES_DB:-warungpos}"

if [ ! -f "$BACKUP_FILE" ]; then
    echo "Backup file not found: $BACKUP_FILE"
    exit 1
fi

echo "[restore] Restoring ${BACKUP_FILE} into ${DB_NAME}..."
gunzip -c "$BACKUP_FILE" | docker exec -i "$CONTAINER" psql -v ON_ERROR_STOP=1 -U "$DB_USER" -d "$DB_NAME"
echo "[restore] Completed successfully."
