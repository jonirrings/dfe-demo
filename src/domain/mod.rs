//! domain — 纯业务概念和规则，零 I/O。
//!
//! 这一层不 import sqlx / axum / tokio。
//! 所有类型都是普通 Rust 结构体，方法只做业务判断。

pub mod cart;
pub mod product;

pub use cart::{Cart, CartError, CartItem};
pub use product::Product;
