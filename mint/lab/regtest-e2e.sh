#!/usr/bin/env bash
# Runs the live-node scenarios: starts BLVM on regtest with the lab config,
# runs mint-lab's regtest-e2e tests against it, and stops the node.
#
#   BLVM_BIN   path to the blvm binary (default: target/release/blvm at the repo root)
#   KEEP_NODE  set to 1 to leave the node running afterwards
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo="$(cd "$here/../.." && pwd)"
blvm="${BLVM_BIN:-$repo/target/release/blvm}"
work="$(mktemp -d -t quay-regtest-XXXXXX)"

if [[ ! -x "$blvm" ]]; then
  echo "blvm not found at $blvm; build it with: cargo build --release --locked" >&2
  exit 2
fi

for port in 18443 18444; do
  if (exec 3<>"/dev/tcp/127.0.0.1/$port") 2>/dev/null; then
    echo "port $port is already in use; stop the other node first" >&2
    exit 2
  fi
done

cp "$here/blvm-regtest.toml" "$work/blvm.toml"
chmod 600 "$work/blvm.toml"
(cd "$work" && exec "$blvm" --network regtest --config blvm.toml --data-dir "$work/data" >"$work/node.log" 2>&1) &
node_pid=$!

stop_node() {
  if [[ "${KEEP_NODE:-0}" != "1" ]]; then
    kill "$node_pid" 2>/dev/null || true
    wait "$node_pid" 2>/dev/null || true
    rm -rf "$work"
  else
    echo "node left running (pid $node_pid), data in $work"
  fi
}
trap stop_node EXIT

# BLVM answers RPC before its chainstate is ready; wait for the chain name.
ready=0
for _ in $(seq 1 90); do
  if [[ -f "$work/data/.cookie" ]] &&
    curl -s -m 2 --user "$(cat "$work/data/.cookie")" \
      -d '{"jsonrpc":"1.0","id":1,"method":"getblockchaininfo","params":[]}' \
      http://127.0.0.1:18443 | grep -q '"chain":"regtest"'; then
    ready=1
    break
  fi
  sleep 1
done
if [[ "$ready" != "1" ]]; then
  echo "BLVM did not come up; see $work/node.log" >&2
  tail -20 "$work/node.log" >&2 || true
  exit 1
fi

export BLVM_RPC_URL="http://127.0.0.1:18443"
export BLVM_COOKIE="$work/data/.cookie"
cargo test --manifest-path "$repo/mint/Cargo.toml" -p mint-lab --features regtest-e2e \
  --test regtest -- --test-threads=1
