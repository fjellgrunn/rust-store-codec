use fjell_store_codec::{MAX_BYTES, StoreCodec, label};
use fjell_types::{Item, Key, loads};
use serde_json::{Value, json};

fn profile(name: &str) -> Value {
    serde_json::from_str(match name {
        "ledger" => include_str!("../fixtures/ledger.json"),
        "cup" => include_str!("../fixtures/cup.json"),
        _ => panic!("bad fixture"),
    })
    .unwrap()
}
fn vectors() -> Value {
    serde_json::from_str(include_str!("../fixtures/wire.json")).unwrap()
}
fn rows() -> Vec<Item> {
    loads(include_str!("../fixtures/ledger-items.json")).unwrap()
}
fn codec() -> StoreCodec {
    StoreCodec::new(&profile("ledger"), "lab_A-0").unwrap()
}

#[test]
fn reference_bytes() {
    for v in vectors()["vectors"].as_array().unwrap() {
        let c = StoreCodec::new(
            &profile(v["domain"].as_str().unwrap()),
            v["scope"].as_str().unwrap(),
        )
        .unwrap();
        let item = Item::new(v["item"].clone()).unwrap();
        let p = c.pack(&item).unwrap();
        assert_eq!(v["space"], p.space);
        assert_eq!(p.space, c.space());
        assert_eq!(p.address, c.address(item.key()).unwrap());
        assert_eq!(p.address, format!("{}:{}", p.space, p.token));
        assert_eq!(p.kind, item.key().kt());
        assert_eq!(v["token"], p.token);
        assert_eq!(v["owner"], p.owner);
        assert_eq!(p.item, item);
        assert_eq!(v["body"], p.body);
        assert_eq!(c.unpack(&p.body, Some(item.key())).unwrap(), item);
        assert_eq!(c.unpack(&p.body, None).unwrap(), item);
    }
}
#[test]
fn reject_bad_input() {
    let c = codec();
    for bad in vectors()["invalid"].as_array().unwrap() {
        assert!(c.unpack(bad.as_str().unwrap(), None).is_err());
    }
    let rows = rows();
    let p = c.pack(&rows[2]).unwrap();
    assert!(c.unpack(&p.body, Some(rows[3].key())).is_err());
    assert!(
        StoreCodec::new(&profile("ledger"), "lab_a-0")
            .unwrap()
            .unpack(&p.body, None)
            .is_err()
    );
    assert!(c.unpack(&"x".repeat(MAX_BYTES + 1), None).is_err());
    assert!(
        c.pack(
            &rows[2]
                .with_field("category", json!("ø".repeat(MAX_BYTES / 2)))
                .unwrap()
        )
        .is_err()
    );
    assert!(
        c.pack(&rows[2].with_field("extra", json!(true)).unwrap())
            .is_err()
    );
    assert!(
        c.address(&rows[1].key().child("entry", "0").unwrap())
            .is_err()
    );
    let reversed = Key::new("statement", "s")
        .unwrap()
        .child("account", "a")
        .unwrap()
        .child("entry", 0)
        .unwrap();
    assert!(c.address(&reversed).is_err());
    assert!(StoreCodec::new(&json!({}), "demo").is_err());
}
#[test]
fn scope_pages_metrics() {
    let mut spec = profile("ledger");
    for s in ["", "-", "a:b", "a.b", "é", " a", "a\n", &"b".repeat(65)] {
        assert!(StoreCodec::new(&spec, s).is_err());
    }
    assert_eq!(label(&"x".repeat(64)).unwrap().len(), 64);
    let c = codec();
    let rows = rows();
    assert_eq!(
        c.group("entry", Some(rows[1].key()), 1000, 1_000_000)
            .unwrap(),
        rows[1].key().token()
    );
    assert_eq!(c.group("account", None, 50, 0).unwrap(), "");
    for (kind, owner) in [
        ("no", None),
        ("account", Some(rows[0].key())),
        ("entry", None),
        ("entry", Some(rows[0].key())),
    ] {
        assert!(c.group(kind, owner, 50, 0).is_err());
    }
    for (limit, offset) in [(0, 0), (1001, 0), (1, 1_000_001)] {
        assert!(c.group("account", None, limit, offset).is_err());
    }
    c.check_metric("entry", "amountMinor").unwrap();
    for (kind, field) in [("entry", "category"), ("entry", "amount"), ("missing", "x")] {
        assert!(c.check_metric(kind, field).is_err());
    }
    spec["items"]["entry"]["fields"]["amountMinor"]["nullable"] = json!(true);
    assert!(
        StoreCodec::new(&spec, "A")
            .unwrap()
            .check_metric("entry", "amountMinor")
            .is_err()
    );
}
#[test]
fn closed_imports() {
    let c = codec();
    let mut rows = rows();
    let cup = loads(include_str!("../fixtures/cup-items.json")).unwrap();
    assert_eq!(
        StoreCodec::new(&profile("cup"), "A")
            .unwrap()
            .snapshot(&cup)
            .unwrap(),
        cup
    );
    assert_eq!(c.snapshot(&rows).unwrap(), rows);
    assert!(c.snapshot(&rows[..4]).is_err());
    assert!(c.snapshot(&rows[2..3]).is_err());
    rows.push(rows[0].clone());
    assert!(c.snapshot(&rows).is_err());
}
