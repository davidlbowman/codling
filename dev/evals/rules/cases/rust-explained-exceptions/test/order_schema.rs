// needs: serde
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Order {
    pub id: u64,
    pub lines: Vec<Line>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[expect(
    dead_code,
    reason = "the shop sends these and we want to notice when they change"
)]
pub struct Line {
    sku: String,
    quantity: u32,
}

#[derive(Debug, Deserialize)]
#[expect( //~
    non_snake_case,
    clippy::struct_field_names
)]
pub struct LegacyOrder {
    pub orderId: u64,
    pub orderNote: String,
}

impl From<LegacyOrder> for Order {
    fn from(old: LegacyOrder) -> Self {
        Self { id: old.orderId, lines: Vec::new(), note: Some(old.orderNote) }
    }
}
