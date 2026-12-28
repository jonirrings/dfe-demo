//! fx/db — SQLite 具体读写函数。
//!
//! 每个函数做一件事：读购物车、读商品、保存购物车。
//! 不含任何业务规则。

use sqlx::SqlitePool;

use crate::domain::{Cart, CartItem, Product};

/// 读取购物车（不存在则返回 None）。
pub async fn get_cart(pool: &SqlitePool, cart_id: &str) -> Result<Option<Cart>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, i32, f64)>(
        "SELECT product_id, product_name, quantity, unit_price
         FROM cart_items WHERE cart_id = ?",
    )
    .bind(cart_id)
    .fetch_all(pool)
    .await?;

    if rows.is_empty() {
        return Ok(None);
    }

    let items: Vec<CartItem> = rows
        .into_iter()
        .map(|(product_id, product_name, quantity, unit_price)| CartItem {
            product_id,
            product_name,
            quantity,
            unit_price,
        })
        .collect();

    Ok(Some(Cart {
        id: cart_id.to_string(),
        items,
    }))
}

/// 读取单个商品（不存在则返回 None）。
pub async fn get_product(
    pool: &SqlitePool,
    product_id: &str,
) -> Result<Option<Product>, sqlx::Error> {
    let row = sqlx::query_as::<_, (String, String, f64, i32)>(
        "SELECT id, name, price, stock FROM products WHERE id = ?",
    )
    .bind(product_id)
    .fetch_optional(pool)
    .await?;

    match row {
        Some((id, name, price, stock)) => Ok(Some(Product { id, name, price, stock })),
        None => Ok(None),
    }
}

/// 列出所有商品 — 纯技术读，可直接从 API 调用。
pub async fn list_products(pool: &SqlitePool) -> Result<Vec<Product>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, f64, i32)>(
        "SELECT id, name, price, stock FROM products ORDER BY id",
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, name, price, stock)| Product { id, name, price, stock })
        .collect())
}

/// 保存购物车 — 先删后插，整体替换。
/// API 层调用（不在 flow 内），体现"flow 准备结果，API 保存"。
pub async fn save_cart(pool: &SqlitePool, cart: &Cart) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM cart_items WHERE cart_id = ?")
        .bind(&cart.id)
        .execute(pool)
        .await?;

    for item in &cart.items {
        sqlx::query(
            "INSERT INTO cart_items (cart_id, product_id, product_name, quantity, unit_price)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&cart.id)
        .bind(&item.product_id)
        .bind(&item.product_name)
        .bind(item.quantity)
        .bind(item.unit_price)
        .execute(pool)
        .await?;
    }

    Ok(())
}
