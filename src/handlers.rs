use axum::{extract::Path, extract::State, Json};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::models::AmountRequest;

pub async fn create_wallet(
    State(pool): State<Pool<Postgres>>,
) -> String {
    let id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    sqlx::query!("INSERT INTO wallets (id, user_id) VALUES ($1, $2)", id, user_id)
        .execute(&pool)
        .await
        .unwrap();

    format!("Wallet created: {}", id);
}


