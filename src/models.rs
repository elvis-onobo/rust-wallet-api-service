use serde::{Deserialize};

#[derive(Deserialize)]
pub struct AmountRequest {
    pub amount: i64,
}