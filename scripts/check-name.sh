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
# No company's cloud AI in the product (owner's rule, 11 and 16 December 2026): the only
# assistant is the Neo Assistant, and the public name of the memory service is the Brain
# (Mozak). Developer tooling (nightly coding, handoff branch names, the developer log) may
# still name the coding tool.
ai=$(git grep -nIiE '\bclaude\b|\bkrang\b' -- . ':!guide' ':!*.pdf' ':!.github' ':!docs/SCHEDULED-CODING*' \
  ':!docs/PROGRESS.md' ':!scripts/nightly-*' ':!scripts/setup-wsl.sh' ':!scripts/register-task.ps1' ':!scripts/check-name.sh' \
  | grep -vE 'claude/')
if [ -n "$ai" ]; then
  echo "Cloud AI or internal nickname found in product text; use \"Neo Assistant\" or \"the Brain\" (Mozak):"
  echo "$ai"
  exit 1
fi
echo "Name check: OK"
