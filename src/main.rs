mod backend;
mod cli;
mod data_query;
mod frontend;
mod types;
use clap::Parser;
use std::str::FromStr;

async fn link_sqlite() -> Result<sqlx::SqlitePool, Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("未找到DATABASE_URL,请检查目录");
    let connect_option =
        sqlx::sqlite::SqliteConnectOptions::from_str(&database_url)?.create_if_missing(true);
    let pool = sqlx::SqlitePool::connect_with(connect_option).await?;
    Ok(pool)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = cli::Cli::parse();
    let pool = link_sqlite().await?;
    match args.model.clone() {
        Some(_) => cli::use_cli(args, pool).await,
        None => frontend::call_tui(&pool).await?,
    }
    Ok(())
}
