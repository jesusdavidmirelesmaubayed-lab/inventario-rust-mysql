mod dao;
mod db;
mod models;
mod ui;

use anyhow::{Context, Result};
use dao::{category_dao::CategoryDao, product_dao::ProductDao};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL")
        .context("No se encontró DATABASE_URL. Crea el archivo .env a partir de .env.example.")?;

    let pool = db::create_pool(&database_url).await?;
    println!("Conexión con MySQL establecida correctamente.");

    let category_dao = CategoryDao::new(pool.clone());
    let product_dao = ProductDao::new(pool);

    if let Err(error) = ui::run(&category_dao, &product_dao).await {
        eprintln!("Ocurrió un error: {error:#}");
    }

    Ok(())
}
