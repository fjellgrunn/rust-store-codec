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
