//! flows — 通过 fx/db 获取数据，应用 domain 规则，返回内存结果。
//!
//! flow 不控制事务，不保存数据。
//! flow 的职责：读取 → 应用规则 → 返回纯内存结果。

pub mod cart_flow;
