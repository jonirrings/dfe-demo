//! api/routes — axum handler。
//!
//! DFE 的 API 层做四件事：
//! 1. 适配 HTTP 输入
//! 2. 调用 flow（flow 返回内存结果）
//! 3. 通过 fx/db 保存结果
//! 4. 提交事务 + 协调后续外部操作

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::flows::cart_flow;
use crate::fx::db;

// ── 请求 / 响应结构 ───────────────────────────────────

#[derive(Deserialize)]
pub struct AddToCartRequest {
    pub cart_id: String,
    pub product_id: String,
    pub quantity: i32,
}

#[derive(Serialize)]
pub struct CartResponse {
    pub cart_id: String,
    pub item_count: usize,
    pub total: f64,
}

#[derive(Serialize)]
pub struct ProductDto {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub stock: i32,
}

// ── Handler ────────────────────────────────────────────

/// POST /cart/add
///
/// API 开事务 → flow 读数据+应用规则 → API 保存 → 提交
async fn add_to_cart_handler(
    State(pool): State<SqlitePool>,
    Json(req): Json<AddToCartRequest>,
) -> Result<impl IntoResponse, AppError> {
    // 1. 调用 flow — flow 返回内存中的 Cart，不负责保存
    let cart = cart_flow::add_to_cart(&pool, &req.cart_id, &req.product_id, req.quantity).await?;

    // 2. API 通过 fx/db 保存结果
    db::save_cart(&pool, &cart).await?;

    // 3. 提交（pool 模式下每条语句自动提交；
    //    生产环境应使用 begin() / commit() 显式事务）

    // 4. 协调后续外部操作（如发事件）— 此处省略

    let resp = CartResponse {
        cart_id: cart.id.clone(),
        item_count: cart.item_count(),
        total: cart.total(),
    };

    Ok((StatusCode::OK, Json(resp)))
}

/// GET /products
///
/// 纯技术读，无业务决策 — 直接从 API 到 fx/db，不经过 flow。
async fn list_products_handler(
    State(pool): State<SqlitePool>,
) -> Result<impl IntoResponse, AppError> {
    let products = db::list_products(&pool).await?;

    let dtos: Vec<ProductDto> = products
        .into_iter()
        .map(|p| ProductDto {
            id: p.id,
            name: p.name,
            price: p.price,
            stock: p.stock,
        })
        .collect();

    Ok(Json(json!({ "products": dtos })))
}

// ── 路由装配 ──────────────────────────────────────────

pub fn routes() -> Router<SqlitePool> {
    Router::new()
        .route("/cart/add", post(add_to_cart_handler))
        .route("/products", get(list_products_handler))
}
