use serve::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct AmountRequest {
    pub amount: i64,
}