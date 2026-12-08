#!/usr/bin/env bash
# Manual spike: will BLVM relay and mine a PQSB-SegWit spend?
#
# Not part of default CI. Do not vendor Espresso's solver into this repo.
# Clone https://github.com/EspressoSystems/pqsb outside the tree, keep lock
# secrets out of git, and record the result in mint/docs/SPIKES.md.
#
# Usage:
#   PQSB_DIR=/path/to/pqsb BLVM_RPC=http://127.0.0.1:18443 mint/lab/pqsb-spike.sh
#
# Levels: 64 first (faster), then 80 (lab default). SegWit P2WSH pins only.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
PQSB_DIR="${PQSB_DIR:-}"
BLVM_RPC="${BLVM_RPC:-http://127.0.0.1:18443}"
LEVEL="${PQSB_LEVEL:-64}"

if [[ -z "$PQSB_DIR" || ! -d "$PQSB_DIR" ]]; then
  cat <<EOF
pqsb-spike: set PQSB_DIR to a clone of https://github.com/EspressoSystems/pqsb
outside this repository. This script does not download the solver.

Then:
  1. Start BLVM with mint/lab/blvm-regtest.toml (see mint/lab/regtest-e2e.sh).
  2. In the PQSB tree, build a SegWit P2WSH lock at level ${LEVEL} (try 64, then 80).
  3. Consensus-check the spend with Bitcoin Core's library.
  4. Re-run this script; it will try sendrawtransaction against BLVM.

Do not activate mint-vault pqsb-gate spends until SPIKES.md records a pass.
EOF
  exit 2
fi

if ! command -v python3 >/dev/null; then
  echo "pqsb-spike: python3 is required to talk to BLVM RPC" >&2
  exit 2
fi

HEX="${PQSB_SPEND_HEX:-}"
if [[ -z "$HEX" ]]; then
  echo "pqsb-spike: set PQSB_SPEND_HEX to the raw SegWit spend (hex)." >&2
  echo "Keep the lock file in ${PQSB_DIR}; do not copy it into ${ROOT}." >&2
  exit 2
fi

python3 - "$BLVM_RPC" "$HEX" <<'PY'
import json, sys, urllib.request

url, raw = sys.argv[1], sys.argv[2]

def rpc(method, params):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode()
    req = urllib.request.Request(url, data=body, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as resp:
        reply = json.loads(resp.read().decode())
    if reply.get("error"):
        raise SystemExit(f"{method}: {reply['error']}")
    return reply.get("result")

info = rpc("getblockchaininfo", [])
chain = info.get("chain")
if chain != "regtest":
    raise SystemExit(f"refusing chain {chain!r}; spike is regtest-only")
accept = rpc("testmempoolaccept", [[raw]])
print(json.dumps({"testmempoolaccept": accept}, indent=2))
if not accept or not accept[0].get("allowed"):
    reject = accept[0] if accept else {}
    raise SystemExit(
        f"BLVM refused the PQSB-SegWit spend: {reject}. "
        "Record this in mint/docs/SPIKES.md and leave SPEND_ACTIVE = false."
    )
txid = rpc("sendrawtransaction", [raw])
print(f"broadcast {txid}")
PY
