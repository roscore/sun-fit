#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
exec python tools/privacy_check.py
