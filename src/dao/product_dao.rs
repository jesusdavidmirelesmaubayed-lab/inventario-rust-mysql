use anyhow::Result;
use sqlx::MySqlPool;

use crate::models::{Product, ProductWithCategory};

pub struct ProductDao {
    pool: MySqlPool,
}

impl ProductDao {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    pub async fn create(
        &self,
        name: &str,
        description: Option<&str>,
        price: rust_decimal::Decimal,
        stock: u32,
        category_id: u64,
    ) -> Result<u64> {
        let result = sqlx::query(
            "INSERT INTO products (name, description, price, stock, category_id) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(name)
        .bind(description)
        .bind(price)
        .bind(stock)
        .bind(category_id)
        .execute(&self.pool)
        .await?;

        Ok(result.last_insert_id())
    }

    pub async fn find_all(&self) -> Result<Vec<ProductWithCategory>> {
        let rows = sqlx::query_as::<_, ProductWithCategory>(
            r#"
            SELECT p.id, p.name, p.description, p.price, p.stock,
                   p.category_id, c.name AS category_name
            FROM products p
            INNER JOIN categories c ON c.id = p.category_id
            ORDER BY p.name
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    pub async fn find_by_id(&self, id: u64) -> Result<Option<Product>> {
        let row = sqlx::query_as::<_, Product>(
            "SELECT id, name, description, price, stock, category_id FROM products WHERE id = ?"
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row)
    }

    pub async fn update(
        &self,
        id: u64,
        name: &str,
        description: Option<&str>,
        price: rust_decimal::Decimal,
        stock: u32,
        category_id: u64,
    ) -> Result<u64> {
        let result = sqlx::query(
            "UPDATE products SET name = ?, description = ?, price = ?, stock = ?, category_id = ? WHERE id = ?"
        )
        .bind(name)
        .bind(description)
        .bind(price)
        .bind(stock)
        .bind(category_id)
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }

    pub async fn delete(&self, id: u64) -> Result<u64> {
        let result = sqlx::query("DELETE FROM products WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected())
    }
}
