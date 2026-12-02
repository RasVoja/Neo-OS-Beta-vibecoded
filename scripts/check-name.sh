#!/bin/sh
# The system is called "Neo Boing Platinum OS" (short: NBPOS) since 18 November 2026.
# Fails when the old names "NeoOS" or "Neo OS" appear in new text.
# Allowed: repository and file names (RasVoja/NeoOS-private, neoos-*.html),
# the "About the name" notes and lines that say the old name was replaced.
cd "$(dirname "$0")/.." || exit 1
hits=$(git grep -nIE '\bNeoOS\b|\bNeo OS\b' -- . ':!guide' ':!*.pdf' ':!scripts/check-name.sh' \
  | grep -vE 'RasVoja/NeoOS|NeoOS-private|neoos-|old name|staro ime|About the name|O imenu|was called|zvao|replaces|_old-neo-os')
if [ -n "$hits" ]; then
  echo "Old name found; use \"Neo Boing Platinum OS\" (or NBPOS):"
  echo "$hits"
  exit 1
fi
echo "Name check: OK"
