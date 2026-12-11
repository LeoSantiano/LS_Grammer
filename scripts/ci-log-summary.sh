#!/usr/bin/env bash
# Turn the important lines of a failed build log into one GitHub annotation, so the failure can be
# read from the run summary (and through the checks API) without downloading logs.
# Usage: ci-log-summary.sh <title> <log-file>
set -u
title="$1"
log="$2"
[ -f "$log" ] || exit 0
lines=$(grep -E '^e: |error(\[E[0-9]+\])?:|ERROR|What went wrong|FAILURE|Caused by|^> |panicked|CMake Error|undefined reference|cannot find' "$log" | head -n 80)
[ -n "$lines" ] || lines=$(tail -n 60 "$log")
msg=$(printf '%s\n' "$lines" | sed -e 's/%/%25/g' -e 's/\r//g' | awk '{printf "%s%%0A", $0}')
echo "::error title=${title}::${msg}"
