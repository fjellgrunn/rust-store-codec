# fjell-store-codec · Rust

Encode complete Items and check the supplied scope, schema version and typed key before returning decoded data.

[Source release 0.1.0](https://github.com/fjellgrunn/rust-store-codec/tree/76282c99f10e72a7dcf1d3153a267ee9643e9eec) · [Tests](tests) · [Integration checks](docs/playbooks.md)

## Encode and verify an Item

Encode entry `0` under account `A`. Decode it in the same scope and confirm the ID type, parent order and value survive. Repeat under account `B` and require a different address. Refuse an encoded body whose key differs from the requested key.

**Public API** · `StoreCodec`, `Packet`, `label`

## Install in an application

Use Rust 1.89 or later with Git. Add this line under `[dependencies]` in `Cargo.toml`.

```toml
fjell-store-codec = { git = "https://github.com/fjellgrunn/rust-store-codec", rev = "76282c99f10e72a7dcf1d3153a267ee9643e9eec" }
```

[API reference](https://getfjell.com/store-codec.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-store-codec) · [Dependencies](https://getfjell.com/architecture.html?language=rust#part-store-codec)

## Run the example

This is a v0.1.0 source project. Start in a clean checkout with Rust 1.89+ with Cargo.
The included account and season fixtures run locally. No service or database is required.

```sh
cargo run --locked --example demo
```

The example returns five rows and reads −1250 minor units from entry zero in statement 2026-11, account acct-7.

```rust
use fjell_store_codec::StoreCodec;
use fjell_types::loads;
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let profile = serde_json::from_str(include_str!("../fixtures/ledger.json"))?;
    let codec = StoreCodec::new(&profile, "demo")?;
    let rows = codec.snapshot(&loads(include_str!("../fixtures/ledger-items.json"))?)?;
    let p = codec.pack(&rows[2])?;
    let entry = codec.unpack(&p.body, Some(rows[2].key()))?;
    println!(
        "{}",
        json!({"space":codec.space(),"rows":rows.len(),"token":p.token,"amountMinor":entry.data()["amountMinor"]})
    );
    Ok(())
}
```

## When to use it

Choose this codec when two storage engines or runtimes must agree on a physical address or compare a complete value byte for byte. Use `pack` for one Item. Use `snapshot` before a whole import to catch duplicate identities, missing parents and dangling references.

For an ordinary local table, a primary key and a database constraint may suffice. For projections, use Fjell Schema. For arbitrary JSON, hydrated graphs, fractional numbers or transparent migration of legacy layouts, choose a different format.

## Format 1

| Property | Contract |
| --- | --- |
| Space | `fjell:s1:<domain>:<version>:<scope>`, case-sensitive. The application assigns a scope of 1–64 ASCII letters, digits, `_` or `-` starting with a letter or digit. |
| Token | Compact JSON array of kind, typed ID and each `[kind, location ID]` pair from nearest parent to root. |
| Address | Space, a colon, then the entire token. Treat as opaque. Never split on colons inside IDs. |
| Owner | Token of the immediate parent with all its own locations, or an empty string for a primary Item. |
| Body | UTF-8 JSON with exactly `item` and `space`. Keys sorted by ASCII, no whitespace, shortest decimal safe integers, no unnecessary escapes, at most 1,048,576 bytes. |
| Read | Give `unpack` the body and the requested key. The codec validates the Item and requires the canonical bytes and address to agree. |

For example, `["entry",0,["statement","2026-11"],["account","acct-7"]]`
identifies one entry. The merchant reference can change without moving the entry.
An account ID of `"0"` remains a string. Optional deletion times and references
are preserved. See [the shared wire vectors](fixtures/wire.json) for exact bytes.

Use a distinct domain name or increment the domain version when the contract
changes. Two unrelated profiles with the same name, version and scope would
share storage. The envelope is neither encrypted nor authenticated. Validate
permissions before constructing a codec. Apply size limits before parsing a
transport, and use a backend with appropriate access controls. The codec
checks a single record's shape without fetching its parents or references.

`group` checks a page of 1–1000 direct children at offset 0–1,000,000.
The metric check accepts only required integer fields. The application still
decides whether summing a field makes sense and enforces common units.

## Verify a change

```sh
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo run --locked --example demo && cargo package --locked --list
```

Use the pinned revisions in this repository. See the [playbooks](docs/playbooks.md)
for failure cases and the [Apache 2.0 license](LICENSE) for terms.
