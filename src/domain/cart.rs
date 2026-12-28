//! domain/cart — 购物车业务规则。

use crate::domain::Product;

/// 购物车中单个商品条目。
#[derive(Debug, Clone)]
pub struct CartItem {
    pub product_id: String,
    pub product_name: String,
    pub quantity: i32,
    pub unit_price: f64,
}

/// 购物车 — 纯内存结构，不持有任何 I/O。
#[derive(Debug, Clone)]
pub struct Cart {
    pub id: String,
    pub items: Vec<CartItem>,
}

impl Cart {
    pub fn new(id: String) -> Self {
        Self {
            id,
            items: Vec::new(),
        }
    }

    /// 应用业务规则：把商品加入购物车。
    ///
    /// 规则：
    /// 1. 数量必须 > 0
    /// 2. 单次添加不超过 MAX_QTY_PER_ADD
    /// 3. 同一商品累计不超过 MAX_QTY_TOTAL
    pub fn add_item(&mut self, product: Product, quantity: i32) -> Result<(), CartError> {
        if quantity <= 0 {
            return Err(CartError::InvalidQuantity);
        }
        if quantity > MAX_QTY_PER_ADD {
            return Err(CartError::QuantityExceedsSingleLimit);
        }

        // 已存在则累加，否则新增
        if let Some(item) = self.items.iter_mut().find(|i| i.product_id == product.id) {
            let new_qty = item.quantity + quantity;
            if new_qty > MAX_QTY_TOTAL {
                return Err(CartError::TotalQuantityExceedsLimit);
            }
            item.quantity = new_qty;
        } else {
            self.items.push(CartItem {
                product_id: product.id,
                product_name: product.name,
                quantity,
                unit_price: product.price,
            });
        }
        Ok(())
    }

    /// 计算总价 — 纯计算，无 I/O。
    pub fn total(&self) -> f64 {
        self.items
            .iter()
            .map(|i| i.quantity as f64 * i.unit_price)
            .sum()
    }

    pub fn item_count(&self) -> usize {
        self.items.len()
    }
}

// ── 业务常量 ──────────────────────────────────────────
const MAX_QTY_PER_ADD: i32 = 10;
const MAX_QTY_TOTAL: i32 = 99;

// ── 领域错误 ──────────────────────────────────────────
#[derive(Debug, Clone, PartialEq)]
pub enum CartError {
    InvalidQuantity,
    QuantityExceedsSingleLimit,
    TotalQuantityExceedsLimit,
    ProductNotFound,
    InsufficientStock,
}

impl std::fmt::Display for CartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidQuantity => write!(f, "数量必须大于 0"),
            Self::QuantityExceedsSingleLimit => write!(f, "单次添加数量超过上限"),
            Self::TotalQuantityExceedsLimit => write!(f, "同一商品累计数量超过上限"),
            Self::ProductNotFound => write!(f, "商品不存在"),
            Self::InsufficientStock => write!(f, "库存不足"),
        }
    }
}

impl std::error::Error for CartError {}
