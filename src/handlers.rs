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

    format!("Wallet created: {}", id)
}


pub async fn credit_wallet(
    Path(wallet_id): Path<Uuid>,
    State(pool): State<Pool<Postgres>>,
    Json(req): Json<AmountRequest>
) -> String {
    let tx_id = Uuid::new_v4();

    let mut tx = pool.begin().await.unwrap();

   sqlx::query!(
        "INSERT INTO transactions
        (id, wallet_id, amount, type, status)
        VALUES ($1, $2, $3, 'credit', 'pending')",
        tx_id,
        wallet_id,
        req.amount
    ).execute(&mut *tx)
    .await
    .unwrap();

    sqlx::query!(
        "UPDATE wallets
         SET balance = balance + $1
         WHERE id = $2",
        req.amount,
        wallet_id
    )
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::query!(
        "UPDATE transactions
         SET status = 'success'
         WHERE id = $1",
        tx_id
    )
    .execute(&mut *tx)
    .await
    .unwrap();

    tx.commit().await.unwrap();
    "Wallet created".into()
}

pub async fn debit_wallet(
    Path(wallet_id): Path<Uuid>,
    State(pool): State<Pool<Postgres>>,
    Json(req): Json<AmountRequest>,
) -> String {
    let balance = sqlx::query_scalar!(
        "SELECT balance FROM wallets WHERE id = $1",
        wallet_id
    ).fetch_one(&pool)
    .await
    .unwrap();

    if balance < req.amount {
        return "Insufficient funds".into();
    }

    let tx_id = Uuid::new_v4();
    let mut tx = pool.begin().await.unwrap();

    sqlx::query!(
        "INSERT INTO transactions
        (id, wallet_id, amount, type, status)
        VALUES ($1, $2, $3, 'debit', 'pending')",
        tx_id,
        wallet_id,
        req.amount
    )
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::query!(
        "UPDATE wallets
         SET balance = balance - $1
         WHERE id = $2",
        req.amount,
        wallet_id
    )
    .execute(&mut *tx)
    .await
    .unwrap();

    sqlx::query!(
        "UPDATE transactions
         SET status = 'success'
         WHERE id = $1",
        tx_id
    )
    .execute(&mut *tx)
    .await
    .unwrap();

    tx.commit().await.unwrap();

    "Wallet debited".into()
}