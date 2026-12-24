#!/usr/bin/env bash
# The checks of this repository, which CI runs by this script (.github/workflows/check.yml).
#
#   scripts/check.sh          every part
#   scripts/check.sh page     the named parts
#
# library   format, lints, docs and tests of the library and the command line, the flake's format and the design note
# page      format, lints and scene test of the page, its build for the browser, and a journey through it in one
#
# It checks what git tracks, so add a new file first. CI checks your branch merged with main.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

parts=("$@")
((${#parts[@]})) || parts=(library page)

flakes=()
for part in "${parts[@]}"; do
  case "$part" in
    library) flakes+=(.) ;;
    page) flakes+=(./page) ;;
    *)
      echo "no part '$part'; the parts are library and page" >&2
      exit 64
      ;;
  esac
done

failed=()
for i in "${!parts[@]}"; do
  echo "=== ${parts[i]}"
  nix flake check "${flakes[i]}" --print-build-logs || failed+=("${parts[i]}")
done
if ((${#failed[@]})); then
  echo "failed: ${failed[*]}" >&2
  exit 1
fi
echo "passed: ${parts[*]}"
