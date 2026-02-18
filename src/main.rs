mod db;
mod handlers;
mod models;
mod background;

use axum::{routing::post, Router};
use db::connect_db;
use handlers::*;
use background::start_worker;


#[tokio::main]
async fn main() {
    println!("Starting the wallet app service");
    let pool = connect_db().await;

    start_worker(pool.clone()).await;

    let app = Router::new()
        .route("/wallets", post(create_wallet))
        .route("/wallets/:id/credit", post(credit_wallet))
        .route("/wallets/:id/debit", post(debit_wallet))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
