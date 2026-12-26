#!/bin/sh
set -eu

CERT_DIR="./infra/nginx/certs/live/warungpos"
DOMAIN="${1:-localhost}"
mkdir -p "$CERT_DIR"

openssl req -x509 -nodes -days 365 -newkey rsa:2048 \
    -keyout "${CERT_DIR}/privkey.pem" \
    -out "${CERT_DIR}/fullchain.pem" \
    -subj "/CN=${DOMAIN}"

echo "Generated self-signed dev certificate in ${CERT_DIR} for CN=${DOMAIN}"
