use sqlx::{Pool, Postgres};
use dotenvy::dotenv;
use std::env;

pub async fn connect_db() -> Pool<Postgres> {
    dotenv().ok();

    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = Pool::<Postgres>::connect(&db_url)
        .await
        .expect("Failed to connect to DB");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Migration failed");

    pool
}