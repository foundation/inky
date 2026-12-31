#!/bin/bash
# Write the attribute tables of the component reference from the registry.
# Usage: bin/sync-docs.sh           write the tables of docs/components.md
#        bin/sync-docs.sh --check   exit 1 if a table is stale
#
# The registry (crates/inky-core/src/components/registry.rs) is the one
# source: the renderer, the validator and `inky components` read it. In
# docs/components.md a table is the text between `<!-- attributes: TAG -->`
# and `<!-- /attributes -->`. To change a table, change the registry and
# run this script. `cargo test` runs the same check.

set -euo pipefail
cd "$(dirname "$0")/.."

if [[ "${1:-}" == "--check" ]]; then
  cargo test --quiet -p inky-core --features pipeline,serialize --test docs
  exit $?
fi

INKY_UPDATE_DOCS=1 cargo test --quiet -p inky-core --features pipeline,serialize --test docs > /dev/null
echo "  -> docs/components.md"
