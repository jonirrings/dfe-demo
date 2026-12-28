//! domain/product — 商品领域模型。

/// 商品 — 纯数据结构，不持有 I/O。
#[derive(Debug, Clone)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub price: f64,
    pub stock: i32,
}

impl Product {
    /// 库存是否满足请求数量 — 纯业务判断。
    pub fn is_available(&self, requested: i32) -> bool {
        self.stock >= requested
    }
}
