#!/usr/bin/env bash
# Extract the text layer of the RCHA PDF with pdftotext.
# Usage: PDF_PATH=/path/to/Inkoranyamuga_y_ikoranabuhanga.pdf ./pipeline/extract_pdf_text.sh
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT_TXT="${OUT_TXT:-$ROOT_DIR/build/inkoranyamuga.txt}"
PDF_URL="https://www.rwandaheritage.gov.rw/fileadmin/user_upload/RCHA/Publications/Published_Books/Inkoranyamuga_y_ikoranabuhanga.pdf"

if [ -z "${PDF_PATH:-}" ]; then
  echo "error: set PDF_PATH to your local copy of the RCHA PDF" >&2
  echo "       download it from: $PDF_URL" >&2
  exit 1
fi

if ! command -v pdftotext >/dev/null 2>&1; then
  echo "error: pdftotext is required but not found in PATH (install Poppler)" >&2
  exit 1
fi

if [ ! -f "$PDF_PATH" ]; then
  echo "error: PDF not found at $PDF_PATH" >&2
  exit 1
fi

mkdir -p "$(dirname "$OUT_TXT")"
pdftotext -layout "$PDF_PATH" "$OUT_TXT"
echo "Extracted text to: $OUT_TXT"
