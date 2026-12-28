//! flows/cart_flow — "加入购物车"流程。
//!
//! 序列：
//! 1. fx/db 读取购物车
//! 2. fx/db 读取商品
//! 3. domain 应用业务规则
//! 4. 返回内存中的 Cart（未持久化）

use sqlx::SqlitePool;

use crate::domain::{Cart, CartError};
use crate::fx::db;

/// flow 层错误 — 包装领域错误和数据库错误。
/// domain 不依赖 sqlx，flow 需要同时处理两者。
#[derive(Debug)]
pub enum FlowError {
    Domain(CartError),
    Db(sqlx::Error),
}

impl From<sqlx::Error> for FlowError {
    fn from(e: sqlx::Error) -> Self {
        Self::Db(e)
    }
}

impl From<CartError> for FlowError {
    fn from(e: CartError) -> Self {
        Self::Domain(e)
    }
}

/// 把商品加入购物车。
///
/// 返回更新后的 Cart（内存态），由 API 层负责持久化。
pub async fn add_to_cart(
    pool: &SqlitePool,
    cart_id: &str,
    product_id: &str,
    quantity: i32,
) -> Result<Cart, FlowError> {
    // ── Step 1: 读取购物车 ──
    let mut cart = match db::get_cart(pool, cart_id).await? {
        Some(c) => c,
        None => Cart::new(cart_id.to_string()),
    };

    // ── Step 2: 读取商品 ──
    let product = db::get_product(pool, product_id)
        .await?
        .ok_or(FlowError::Domain(CartError::ProductNotFound))?;

    // ── Step 3: 应用业务规则（domain）──
    if !product.is_available(quantity) {
        return Err(FlowError::Domain(CartError::InsufficientStock));
    }
    cart.add_item(product, quantity)?;

    // ── Step 4: 返回内存结果（未保存）──
    Ok(cart)
}
