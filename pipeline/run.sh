#!/usr/bin/env bash
# Build data/dictionary.json from your local copy of the RCHA PDF.
# Usage: PDF_PATH=/path/to/Inkoranyamuga_y_ikoranabuhanga.pdf ./pipeline/run.sh
set -euo pipefail

PIPELINE_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_DIR="$(cd "$PIPELINE_DIR/.." && pwd)"
BUILD_DIR="$PIPELINE_DIR/build"

"$PIPELINE_DIR/extract_pdf_text.sh"

# The committed data/dictionary.json gives the Entry IDs (it is read before
# it is written again).
python3 "$PIPELINE_DIR/parse_entries.py" \
  --input "$BUILD_DIR/inkoranyamuga.txt" \
  --registry "$REPO_DIR/data/dictionary.json" \
  --json-output "$REPO_DIR/data/dictionary.json" \
  --csv-output "$BUILD_DIR/dictionary.csv" \
  --short-list "$PIPELINE_DIR/short_list.json" \
  --report-dir "$BUILD_DIR"

python3 "$PIPELINE_DIR/validate_entries.py" \
  --input "$REPO_DIR/data/dictionary.json" \
  --report "$BUILD_DIR/validation_report.json"

echo "Pipeline complete: $REPO_DIR/data/dictionary.json"
