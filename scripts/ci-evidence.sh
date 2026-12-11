#!/usr/bin/env bash
# Report device test evidence as GitHub annotations, which can be read from the run page and the
# checks API.
#   ci-evidence.sh summary <summary.txt>   one notice with every line, one error listing failures
#   ci-evidence.sh image <name> <png>      a small JPEG of a screenshot, base64 in up to 10 notices
set -u
case "$1" in
  summary)
    [ -f "$2" ] || { echo "::error title=Device test::No summary was written."; exit 0; }
    all=$(sed -e 's/%/%25/g' "$2" | awk '{printf "%s%%0A", $0}')
    echo "::notice title=Device test results::${all}"
    if grep -q '^FAIL' "$2"; then
      bad=$(grep '^FAIL' "$2" | sed -e 's/%/%25/g' | awk '{printf "%s%%0A", $0}')
      echo "::error title=Device test failures::${bad}"
    fi
    ;;
  image)
    name="$2"
    png="$3"
    [ -f "$png" ] || exit 0
    if [ "${png##*.}" = "jpg" ]; then
      jpg="$png"
    else
      command -v convert > /dev/null || sudo apt-get install -y -qq imagemagick > /dev/null
      jpg="${RUNNER_TEMP:-/tmp}/$name.jpg"
      convert "$png" -resize 300x -strip -quality 45 "$jpg"
    fi
    b64=$(base64 -w0 "$jpg")
    n=$(( (${#b64} + 3499) / 3500 ))
    [ "$n" -le 10 ] || { echo "::warning title=shot:$name::Screenshot too large to report ($n parts)."; exit 0; }
    for k in $(seq 0 $((n - 1))); do
      echo "::notice title=shot:$name:$((k + 1))/$n::${b64:$((k * 3500)):3500}"
    done
    ;;
esac
