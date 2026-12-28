//! DFE Demo — Domain–Flow–Effects 架构示例。
//!
//! 启动：cargo run
//! 数据库：SQLite（自动创建 dfe.db）

mod api;
mod domain;
mod error;
mod flows;
mod fx;

use axum::Router;
use sqlx::sqlite::SqlitePoolOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ── 数据库连接 ──
    let pool = SqlitePoolOptions::new()
        .connect("sqlite:///tmp/dfe-demo.db")
        .await?;

    // ── 执行迁移 ──
    sqlx::raw_sql(include_str!("../migrations/001_init.sql"))
        .execute(&pool)
        .await?;

    // ── 路由装配 ──
    let app = Router::new()
        .route("/health", axum::routing::get(|| async { "OK" }))
        .merge(api::routes())
        .with_state(pool);

    // ── 启动服务 ──
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("DFE Demo listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await?;

    Ok(())
}
