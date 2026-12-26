#!/usr/bin/env bash
set -euo pipefail

# One-command Android APK release script for WarungPOS.
# Usage:
#   ./infra/scripts/release_apk.sh
#   ./infra/scripts/release_apk.sh 1.1.0 "Perbaikan bug dan fitur baru"
#   ./infra/scripts/release_apk.sh 1.2.0 "Update wajib" --force
#   ./infra/scripts/release_apk.sh 1.2.0 "Catatan" --base-url https://api.domain-anda.com

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/../.." && pwd)"
PUBSPEC_FILE="${ROOT_DIR}/mobile/pubspec.yaml"
MOBILE_DIR="${ROOT_DIR}/mobile"
BACKEND_ENV="${ROOT_DIR}/backend/.env"
RELEASES_DIR="${ROOT_DIR}/backend/releases"
DEFAULT_BASE_URL="https://selection-polyester-negligent.ngrok-free.dev"

NEW_VERSION=""
RELEASE_NOTES="Perbaikan bug dan peningkatan performa"
FORCE_UPDATE="false"
BASE_URL=""

while [[ $# -gt 0 ]]; do
  case "$1" in
    --force)
      FORCE_UPDATE="true"
      shift
      ;;
    --base-url)
      BASE_URL="${2:-}"
      if [[ -z "${BASE_URL}" ]]; then
        echo "Error: --base-url memerlukan nilai URL" >&2
        exit 1
      fi
      shift 2
      ;;
    -h|--help)
      sed -n '3,9p' "$0"
      exit 0
      ;;
    *)
      if [[ -z "${NEW_VERSION}" ]]; then
        NEW_VERSION="$1"
      else
        RELEASE_NOTES="$1"
      fi
      shift
      ;;
  esac
done

if [[ ! -f "${PUBSPEC_FILE}" ]]; then
  echo "Error: pubspec.yaml tidak ditemukan di ${PUBSPEC_FILE}" >&2
  exit 1
fi

CURRENT_RAW="$(grep -E '^version:' "${PUBSPEC_FILE}" | head -n1 | sed -E 's/^version:[[:space:]]*//' | tr -d '\r')"
if [[ ! "${CURRENT_RAW}" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)\+([0-9]+)$ ]]; then
  echo "Error: format version di pubspec.yaml tidak valid: '${CURRENT_RAW}' (harus X.Y.Z+N)" >&2
  exit 1
fi

CUR_MAJOR="${BASH_REMATCH[1]}"
CUR_MINOR="${BASH_REMATCH[2]}"
CUR_PATCH="${BASH_REMATCH[3]}"
CUR_BUILD="${BASH_REMATCH[4]}"
NEW_BUILD=$((CUR_BUILD + 1))

if [[ -z "${NEW_VERSION}" ]]; then
  NEW_VERSION="${CUR_MAJOR}.${CUR_MINOR}.$((CUR_PATCH + 1))"
fi

if [[ ! "${NEW_VERSION}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
  echo "Error: format versi tidak valid '${NEW_VERSION}' (contoh: 1.1.0)" >&2
  exit 1
fi

# Resolve public base URL for APK download link
if [[ -z "${BASE_URL}" ]]; then
  BASE_URL="${APP_PUBLIC_URL:-}"
fi
if [[ -z "${BASE_URL}" && -f "${BACKEND_ENV}" ]]; then
  EXISTING_DL="$(grep -E '^MOBILE_APK_DOWNLOAD_URL=' "${BACKEND_ENV}" | head -n1 | cut -d= -f2- | sed -E 's/^"(.*)"$/\1/' | tr -d '\r' || true)"
  if [[ -n "${EXISTING_DL}" ]]; then
    BASE_URL="$(python3 -c 'import sys, urllib.parse; u = urllib.parse.urlparse(sys.argv[1]); print(f"{u.scheme}://{u.netloc}" if u.scheme and u.netloc else "")' "${EXISTING_DL}")"
  fi
fi
if [[ -z "${BASE_URL}" ]]; then
  BASE_URL="${DEFAULT_BASE_URL}"
fi
BASE_URL="${BASE_URL%/}"

APK_FILENAME="warungpos-v${NEW_VERSION}.apk"
DOWNLOAD_URL="${BASE_URL}/releases/${APK_FILENAME}"

echo "=========================================="
echo "WarungPOS APK Release"
echo "  Versi lama  : ${CURRENT_RAW}"
echo "  Versi baru  : ${NEW_VERSION}+${NEW_BUILD}"
echo "  Force update: ${FORCE_UPDATE}"
echo "  Download URL: ${DOWNLOAD_URL}"
echo "  Catatan     : ${RELEASE_NOTES}"
echo "=========================================="

# 1. Update pubspec.yaml version
python3 - "${PUBSPEC_FILE}" "${NEW_VERSION}+${NEW_BUILD}" <<'PY'
import re, sys
path, new_ver = sys.argv[1], sys.argv[2]
with open(path, "r", encoding="utf-8") as f:
    text = f.read()
updated, count = re.subn(r"^version:\s*.*$", f"version: {new_ver}", text, count=1, flags=re.MULTILINE)
if count != 1:
    sys.exit("Gagal memperbarui baris version di pubspec.yaml")
with open(path, "w", encoding="utf-8") as f:
    f.write(updated)
PY

# 2. Build Android release APK
echo "[1/3] Menjalankan flutter build apk --release..."
(cd "${MOBILE_DIR}" && flutter build apk --release)

# 3. Copy APK to backend/releases/
mkdir -p "${RELEASES_DIR}"
BUILT_APK="${MOBILE_DIR}/build/app/outputs/flutter-apk/app-release.apk"
DEST_APK="${RELEASES_DIR}/${APK_FILENAME}"
echo "[2/3] Menyalin APK ke ${DEST_APK}..."
cp -f "${BUILT_APK}" "${DEST_APK}"

# 4. Atomically update backend/releases/latest.json
MANIFEST_FILE="${RELEASES_DIR}/latest.json"
MANIFEST_TMP="${RELEASES_DIR}/latest.json.tmp"
echo "[3/3] Memperbarui ${MANIFEST_FILE}..."
python3 - "${MANIFEST_FILE}" "${MANIFEST_TMP}" "${NEW_VERSION}" "${NEW_BUILD}" "${FORCE_UPDATE}" "${DOWNLOAD_URL}" "${RELEASE_NOTES}" <<'PY'
import json, os, sys

manifest_path, tmp_path, version, build_str, force_str, download_url, notes = sys.argv[1:]
new_build = int(build_str)
force_update = force_str.lower() == "true"

min_supported = 1
if os.path.exists(manifest_path):
    try:
        with open(manifest_path, "r", encoding="utf-8") as f:
            prev = json.load(f)
            min_supported = int(prev.get("min_supported_build_number", 1))
    except Exception:
        min_supported = 1

if force_update:
    min_supported = new_build

payload = {
    "latest_version": version,
    "latest_build_number": new_build,
    "min_supported_build_number": min_supported,
    "force_update": force_update,
    "download_url": download_url,
    "release_notes": notes,
}

with open(tmp_path, "w", encoding="utf-8") as f:
    json.dump(payload, f, ensure_ascii=False, indent=2)
    f.write("\n")

os.replace(tmp_path, manifest_path)
PY

echo ""
echo "Selesai! Rilis v${NEW_VERSION} (Build ${NEW_BUILD}) aktif."
echo "  APK      : ${DEST_APK}"
echo "  Manifest : ${MANIFEST_FILE}"
echo "  URL      : ${DOWNLOAD_URL}"
echo "Backend membaca latest.json langsung — TIDAK perlu edit .env atau restart warungpos-api."
