### Handling Migrations

1) Install SQLx CLI
cargo install sqlx-cli --no-default-features --features postgres

2) Initialize Migrations Folder

Inside your project:

`sqlx migrate add init_wallet`

3) Write Your Schema in Migration File

Edit the generated file and add your sql.

Run Migrations

`sqlx migrate run`
