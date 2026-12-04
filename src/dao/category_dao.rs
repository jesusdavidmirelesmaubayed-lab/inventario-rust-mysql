use anyhow::Result;
use sqlx::MySqlPool;

use crate::models::Category;

pub struct CategoryDao {
    pool: MySqlPool,
}

impl CategoryDao {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, name: &str, description: Option<&str>) -> Result<u64> {
        let result = sqlx::query(
            "INSERT INTO categories (name, description) VALUES (?, ?)"
        )
        .bind(name)
        .bind(description)
        .execute(&self.pool)
        .await?;

        Ok(result.last_insert_id())
    }

    pub async fn find_all(&self) -> Result<Vec<Category>> {
        let rows = sqlx::query_as::<_, Category>(
            "SELECT id, name, description FROM categories ORDER BY name"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows)
    }

    pub async fn update(&self, id: u64, name: &str, description: Option<&str>) -> Result<u64> {
        let result = sqlx::query(
            "UPDATE categories SET name = ?, description = ? WHERE id = ?"
        )
        .bind(name)
        .bind(description)
        .bind(id)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }

    pub async fn delete(&self, id: u64) -> Result<u64> {
        let result = sqlx::query("DELETE FROM categories WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(result.rows_affected())
    }
}
