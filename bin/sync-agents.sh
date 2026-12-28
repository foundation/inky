#!/bin/bash
# Copy the guide for AI agents to every place that ships it.
# Usage: bin/sync-agents.sh           copy docs/agents.md to each place
#        bin/sync-agents.sh --check   exit 1 if a copy is stale
#
# docs/agents.md is the one source. Each package ships a copy as AGENTS.md,
# and `inky init` writes it into a new project (crates/inky-cli/src/agents.md
# is built into the command). The copies have no front matter: that part of
# docs/agents.md is for the documentation site.

set -euo pipefail
cd "$(dirname "$0")/.."

TARGETS=(
  bindings/node/AGENTS.md
  bindings/php/AGENTS.md
  bindings/python/src/inky/AGENTS.md
  bindings/ruby/AGENTS.md
  crates/inky-cli/src/agents.md
)

# The guide without its front matter and the blank lines after it.
guide() {
  awk '
    NR == 1 && $0 == "---" { front = 1; next }
    front == 1 { if ($0 == "---") front = 2; next }
    !started && $0 == "" { next }
    { started = 1; print }
  ' docs/agents.md
}

if [[ "${1:-}" == "--check" ]]; then
  stale=0
  for target in "${TARGETS[@]}"; do
    if ! guide | cmp -s - "$target"; then
      echo "stale: $target (run bin/sync-agents.sh)"
      stale=1
    fi
  done
  exit $stale
fi

for target in "${TARGETS[@]}"; do
  guide > "$target"
  echo "  -> $target"
done
