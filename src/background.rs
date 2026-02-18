use sqlx::{Pool, Postgres};
use tokio::time::{sleep, Duration};

pub async fn start_worker(pool: Pool<Postgres>) {
    tokio::spawn(
        async move {
            loop {
                reconcile(&pool).await;
                sleep(Duration::from_secs(60)).await;
            }
        }
    );
}

async fn reconcile(pool: &Pool<Postgres>) {
    let pending = sqlx::query!(
        "SELECT id FROM transactions WHERE status = 'pending'"
    ).fetch_all(pool)
    .await
    .unwrap();

    for tx in pending {
        sqlx::query!(
            "UPDATE transactions SET status = 'failed' WHERE id = $1",
            tx.id
        )
        .execute(pool)
        .await
        .unwrap();
    }

    println!("Reconciliation complete")
}