# DFE Demo — Domain–Flow–Effects 架构示例

用 axum + sqlx + SQLite 实践 [DFE（Domain–Flow–Effects）架构](https://dfe.gnbit.com/en/manifest/)。

## 架构

### 四层职责

| 层 | 目录 | 职责 | 依赖 |
|---|---|---|---|
| **domain/** | `src/domain/` | 纯业务概念和规则，零 I/O | 无 |
| **flows/** | `src/flows/` | 通过 `fx/db` 获取数据，应用 domain 规则，返回内存结果 | domain, fx |
| **fx/** | `src/fx/` | 数据库和其他外部系统的具体函数 | domain |
| **api/** | `src/api/` | 适配 HTTP 输入，控制事务，保存结果，协调外部操作 | flows, fx, domain |

### 请求序列（以"加入购物车"为例）

```
API 开事务
    → flow 通过 fx/db 读取购物车 + 商品
    → flow 应用 domain 规则（库存检查、数量上限）
    → flow 返回内存中的 Cart（未持久化）
    → API 通过 fx/db 保存 Cart
    → API 提交
    → API 协调后续外部操作（如发事件）
```

关键区分：**在内存中修改购物车 ≠ 持久化它**。flow 准备结果，API 保存它。保持这个区分比让每个请求穿过一条完全相同的组件链更重要。

### 纯技术读直接 API → fx/db

`GET /products` 不含业务决策，直接从 API 调 `fx/db::list_products`，不经过 flow。

## 项目结构

```
dfe-demo/
├── Cargo.toml
├── migrations/
│   └── 001_init.sql          # 建表 + 种子数据
└── src/
    ├── main.rs               # 启动入口
    ├── error.rs              # 统一错误类型（AppError）
    ├── domain/                # 纯业务规则
    │   ├── mod.rs
    │   ├── cart.rs           # Cart / CartItem / 业务规则
    │   └── product.rs        # Product / is_available()
    ├── flows/                # 读取 + 应用规则 + 返回内存结果
    │   ├── mod.rs
    │   └── cart_flow.rs      # add_to_cart 流程
    ├── fx/                   # 数据库具体函数
    │   ├── mod.rs
    │   └── db.rs             # get_cart / get_product / save_cart / list_products
    └── api/                  # HTTP 适配 + 事务控制
        ├── mod.rs
        └── routes.rs         # POST /cart/add + GET /products
```

## 快速开始

```bash
# 编译
cargo build

# 启动（自动创建 SQLite 数据库并执行迁移）
cargo run

# 服务监听 http://0.0.0.0:3000
```

## API

### GET /health

健康检查。

```bash
curl http://localhost:3000/health
# OK
```

### GET /products

列出所有商品（纯技术读，直接 API → fx/db）。

```bash
curl http://localhost:3000/products
```

### POST /cart/add

把商品加入购物车。

```bash
curl -X POST http://localhost:3000/cart/add \
  -H 'Content-Type: application/json' \
  -d '{"cart_id":"c1","product_id":"p001","quantity":2}'
```

请求体：

```json
{
  "cart_id": "c1",
  "product_id": "p001",
  "quantity": 2
}
```

响应：

```json
{
  "cart_id": "c1",
  "item_count": 1,
  "total": 179.98
}
```

### 业务规则

domain 层 `Cart::add_item` 实现以下规则：

| 规则 | 触发条件 | 错误信息 |
|---|---|---|
| 数量必须 > 0 | `quantity <= 0` | 数量必须大于 0 |
| 单次添加上限 | `quantity > 10` | 单次添加数量超过上限 |
| 累计数量上限 | 同一商品累计 > 99 | 同一商品累计数量超过上限 |
| 库存检查 | `product.stock < quantity` | 库存不足 |
| 商品存在性 | product_id 不存在 | 商品不存在 |

## 依赖

- [axum](https://docs.rs/axum) 0.8 — HTTP 框架
- [sqlx](https://docs.rs/sqlx) 0.8 (SQLite) — 异步数据库
- [tokio](https://docs.rs/tokio) — 异步运行时
- [serde](https://docs.rs/serde) — JSON 序列化/反序列化

## 设计决策

### 为什么 flow 不控制事务？

DFE 的核心原则：**flow 准备结果，API 保存它**。flow 专注于"读取 + 应用规则 + 返回内存结果"，事务边界由 API 层掌握。这样 flow 可以被独立测试（mock fx），API 层可以灵活决定何时提交、何时回滚。

### 为什么 domain 不依赖 sqlx？

domain 层是纯业务规则的所在地。如果它依赖 sqlx，就无法在不引入数据库的情况下测试业务规则，也不容易被其他 flow 或纯计算场景复用。domain 的类型都是普通 Rust 结构体，方法只做业务判断。

### 为什么 flow 有 FlowError 而不是直接返回 CartError？

flow 同时调用 `fx/db`（返回 `sqlx::Error`）和 `domain`（返回 `CartError`），需要同时处理两种错误。`FlowError` 包装两者，`From` trait 自动转换。domain 层保持零依赖，flow 层负责桥接。

### 何时需要引入 trait？

如果将来需要可互换的数据库实现或更强的边界隔离，trait 是正确的方案。DFE 不禁止它——它只是要求抽象为具体需求服务，而不是为提前选定的结构而存在。
