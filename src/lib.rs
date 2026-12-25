//! Format 1 for checked, full Fjell snapshots. A scope is an address component,
//! never a grant of access. Construct one codec per authorized scope.
#![forbid(unsafe_code)]
use fjell_schema as schema;
use fjell_types::{Error, Item, Key, Result, check};
use serde_json::{Value, json};

pub const MAX_BYTES: usize = 1_048_576;

fn invalid<T>(_: T) -> Error {
    Error::Invalid("invalid Fjell storage record")
}

/// Labels are opaque and case-sensitive. A colon separates parts of a physical key.
pub fn label(value: &str) -> Result<&str> {
    check(
        (1..=64).contains(&value.len())
            && value.as_bytes()[0].is_ascii_alphanumeric()
            && value
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'),
        "invalid label",
    )?;
    Ok(value)
}

pub struct Packet {
    pub address: String,
    pub space: String,
    pub token: String,
    pub kind: String,
    pub owner: String,
    pub body: String,
    pub item: Item,
}

pub struct StoreCodec {
    model: schema::Domain,
    kinds: Value,
    space: String,
}

impl StoreCodec {
    pub fn new(profile: &Value, scope: &str) -> Result<Self> {
        let model = schema::domain(profile).map_err(invalid)?;
        let kind = profile["name"].as_str().ok_or_else(|| invalid(()))?;
        // The schema already checked a positive safe integer. A parsed 1.0
        // and 1 have the same namespace.
        let version = profile["version"].as_f64().ok_or_else(|| invalid(()))? as u64;
        Ok(Self {
            model,
            kinds: profile["items"].clone(),
            space: format!("fjell:s1:{kind}:{version}:{}", label(scope)?),
        })
    }

    pub fn space(&self) -> &str {
        &self.space
    }

    pub fn address(&self, request: &Key) -> Result<String> {
        schema::key(&self.model, &json!(request)).map_err(invalid)?;
        Ok(format!("{}:{}", self.space, request.token()))
    }

    /// Resolve a direct parent token and validate the full coordinate and page.
    pub fn group(
        &self,
        kind: &str,
        owner: Option<&Key>,
        limit: usize,
        offset: usize,
    ) -> Result<String> {
        check(
            (1..=1000).contains(&limit) && offset <= 1_000_000,
            "invalid page",
        )?;
        let parents = self.kinds[kind]["parents"]
            .as_array()
            .ok_or(Error::Invalid("unknown kind"))?;
        if let Some(key) = owner {
            schema::key(&self.model, &json!(key)).map_err(invalid)?;
            check(
                parents.first().and_then(Value::as_str) == Some(key.kt()),
                "unexpected parent",
            )?;
            Ok(key.token())
        } else {
            check(parents.is_empty(), "parent required")?;
            Ok(String::new())
        }
    }

    /// Only required integer fields may be summed in a report.
    pub fn check_metric(&self, kind: &str, field: &str) -> Result<()> {
        let metric = &self.kinds[kind]["fields"][field];
        check(
            metric["type"] == "integer" && metric["nullable"] != true,
            "invalid metric",
        )
    }

    pub fn snapshot(&self, rows: &[Item]) -> Result<Vec<Item>> {
        let data = Value::Array(rows.iter().map(|item| item.data().clone()).collect());
        schema::snapshot(&self.model, &data)
            .map_err(invalid)?
            .into_iter()
            .map(Item::new)
            .collect()
    }

    pub fn pack(&self, value: &Item) -> Result<Packet> {
        let item = Item::new(schema::item(&self.model, value.data()).map_err(invalid)?)?;
        let token = item.key().token();
        let mut envelope = json!({"item":item.data(),"space": self.space});
        // Dependencies can enable serde_json's preserve_order feature.
        envelope.sort_all_objects();
        let body = envelope.to_string();
        check(body.len() <= MAX_BYTES, "oversized record")?;
        Ok(Packet {
            address: format!("{}:{token}", self.space),
            space: self.space.clone(),
            token,
            kind: item.key().kt().to_owned(),
            owner: item.key().parent().map(|p| p.token()).unwrap_or_default(),
            body,
            item,
        })
    }

    /// Byte-for-byte format checks catch duplicate members and wrong scopes,
    /// even when a JSON parser would otherwise normalize the input.
    pub fn unpack(&self, body: &str, expected: Option<&Key>) -> Result<Item> {
        check(body.len() <= MAX_BYTES, "oversized record")?;
        let mut envelope: Value = serde_json::from_str(body).map_err(invalid)?;
        let value = envelope
            .as_object_mut()
            .and_then(|m| m.remove("item"))
            .ok_or_else(|| invalid(()))?;
        let packet = self.pack(&Item::new(value)?)?;
        check(packet.body == body, "unexpected storage format")?;
        if let Some(key) = expected {
            check(packet.address == self.address(key)?, "wrong address")?;
        }
        Ok(packet.item)
    }
}
