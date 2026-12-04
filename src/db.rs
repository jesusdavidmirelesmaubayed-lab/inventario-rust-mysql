use anyhow::{Context, Result};
use sqlx::{mysql::MySqlPoolOptions, MySqlPool};

pub async fn create_pool(database_url: &str) -> Result<MySqlPool> {
    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .context("No fue posible conectar con MySQL. Verifica DATABASE_URL y que el servidor esté activo.")?;

    Ok(pool)
}
