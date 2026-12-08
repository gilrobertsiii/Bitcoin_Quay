# Core-query totals contract

This is the information-sharing beachhead between a credit union’s core banking system and Bitcoin Quay. It is **not** a payment rail, desk API, or member data feed.

## Connector name

The shipped profile connector is `core-query`. Galoy is a preferred **producer** of this report; the vendor decision id on an approved integration intent distinguishes Galoy from another core. Do not add a separate `galoy` connector name to profiles.

## Schema (`CoreTotals`)

One JSON object per report. Four fields only:

| Field | Type | Meaning |
| --- | --- | --- |
| `unit` | string | Ledger unit (for example `sat`) |
| `member_liabilities_minor` | unsigned integer | Aggregate member rail liabilities in minor units — **reported, not equated to mint notes** |
| `net_settled_minor` | signed integer | Credited receives minus settled payments (member operations, not treasury) |
| `closed_minor` | unsigned integer | Receives the mint closed back to the core (suspense credit) |

- No member identifiers, names, PAN, ACH files, or keys.
- Unknown top-level keys may be ignored (forward compatible).
- Do **not** add a `members` array or per-member rows to this schema.

Example (match): see `totals.match.json`. Example (intentional mismatch for tests): see `totals.mismatch.json`.

## How Quay consumes it

- **Governance-only** (`credit-union` profile, no enclosed mint): Maker/Checker approve an `integration` intent on `core-query` with a vendor decision id. No totals file is required.
- **Mint lab** (`credit-union-mint`): `mint-auditor --core-totals <path>` reads this JSON read-only. The auditor compares `net_settled_minor` and `closed_minor` to mint enclosure books. A mismatch surfaces as `core_total_mismatch` in the examiner export.

## Two tenant types, one format

| Tenant | Who writes the file |
| --- | --- |
| Already runs Galoy | Galoy books (sandbox first), exported read-only |
| Does not run Galoy | The core they already use, **or** a Galoy lab tenant clearly labeled **not** the system of record |

Core conversion is out of scope for this beachhead. The bytes are the same in both cases.

## Explicitly out of scope

- Invoices, desk service tokens, Lightning quotes, vault co-sign, or Galoy executing a Quay-approved payout
- Live `X-Quay-Operation-Id` loops, Bria, Cala, or vendoring Galoy’s closed core in this repository

This describes control design. It is not a certification or an endorsement of any vendor.