# Store Codec playbooks · Rust

## Choose the boundary

Can another runtime read precisely the record I wrote? Two teams can use registration zero in the same season. Store Codec keeps the ID type, both parents and the authorized scope in the address, and checks that the body still belongs there.

For an ordinary local table, a primary key and a database constraint may suffice. For projections, use Fjell Schema. For arbitrary JSON, hydrated graphs, fractional numbers or transparent migration of legacy layouts, choose a different format.

## Bring an existing store across

1. Freeze one synthetic export and its domain. Bind the scope on the server. Check one full account, one contained entry and its independent merchant.
2. Pass the complete batch through `snapshot` before staging. Check identities and references, then encode each Item. Keep the old store authoritative.
3. For every row, unpack the destination bytes with the expected key and compare all fields. Also count records and compare per-parent totals in one unit. A matching total alone can hide a misrouted entry.
4. Stop on mismatches. Preserve the original and stage a corrected export in a fresh space. Route reads to a new space only after policy and reconciliation checks.

## Probe the limits

- In `fixtures/wire.json` compare the same positive vectors across TypeScript, Python and Rust. Include non-ASCII labels, escaped controls, deleted time, negative integers and null fields.
- Exchange two bodies between adjacent keys and confirm both reads fail. Change only scope case, add a duplicate JSON member and try the numeric ID as a string.
- Remove the referenced merchant. The individual entry is still well-formed. A closed import must fail. Restore it and repeat.
- Do not replace an unreadable value. Preserve it for the authorized operator and pin the old reader to the old format.

## Evidence for review

```sh
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo && cargo package --locked --list
```

The example returns five rows and reads −1250 minor units from entry zero in statement 2026-11, account acct-7.

A validated envelope proves shape and address consistency. It cannot prove origin, freshness, authorization or durable storage.

Return the commit, observed pass/fail counts, one positive and one negative case, plus any unverified behavior. Never paste the connection string, document, physical address or customer identifiers.
