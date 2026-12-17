/// HR API 端点定义。
pub mod api_endpoints;
/// HR 通用模型定义。
pub mod models;
/// 请求体 JSON 序列化（可注入失败臂）。
///
/// 调用方在相关业务 feature 下；`test` 以便离线覆盖 Err 臂。
#[cfg(any(
    feature = "hire",
    feature = "okr",
    feature = "attendance",
    feature = "performance",
    feature = "corehr",
    feature = "compensation",
    test
))]
pub(crate) mod serialize_body;
/// 域无关的 HR 共享原型类型（i18n 文本、ID+name 引用、分页壳等）。
pub mod shared_models;

/// 重新导出模型类型
pub use self::models::*;
#[cfg(any(
    feature = "hire",
    feature = "okr",
    feature = "attendance",
    feature = "performance",
    feature = "corehr",
    feature = "compensation"
))]
pub(crate) use self::serialize_body::{
    serialize_query_array, serialize_request_body, serialize_request_body_field,
};
