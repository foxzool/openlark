//! 🚀 OpenLark Client Library
//!
//! 现代化的飞书开放平台 Rust SDK，提供简洁、类型安全的 API 访问
//! 集成 CoreError 企业级错误处理系统，提供全面的错误管理和恢复建议
//!
//! > 普通用户请优先使用根 crate `openlark`。
//! >
//! > `openlark-client` 保留为高级入口：适合只想复用统一客户端层，或明确需要直接控制客户端 feature 组合的场景。
//!
//! Canonical 公开入口约定：
//!
//! - 运行时入口优先使用 [`Client`] / [`ClientBuilder`]
//! - 导入优先使用 `openlark_client::prelude::*`
//! - 业务调用优先从 `client.<domain>` 字段链开始
//!
//! 普通用户请优先使用根 crate `openlark`；本 crate 保留为高级入口。
//!
//! ## 核心特性
//!
//! - **🎯 Feature-driven**: 基于编译时功能标志的模块化设计
//! - **⚡ 零配置**: 支持从环境变量自动配置客户端
//! - **🔒 类型安全**: 完全编译时验证的 API 调用
//! - **🚀 异步优先**: 完全异步的客户端实现
//! - **🏗️ 现代构建器**: 流畅的构建器模式 API
//! - **🔍 能力诊断**: 编译期能力 catalog（字段唯一 / 禁用 feature 不产字段，trybuild 保证）
//! - **🛡️ 企业级**: 基于 CoreError 的高级错误处理、重试和监控支持
//! - **🌐 中文优先**: 100% 中文错误消息和文档，专为中国开发者优化
//!
//! ## 快速开始
//!
//! ### 基础用法
//!
//! ```rust,no_run
//! use openlark_client::prelude::*;
//!
//! #[tokio::main]
//! async fn main() -> Result<()> {
//!     // 从环境变量创建客户端（推荐）
//!     let client = Client::from_env()?;
//!
//!     // 单入口：meta 链式字段访问（需要对应 feature）
//!     // - 通讯：client.communication.im...
//!     // - 文档：client.docs.config()...
//!     // - 认证：client.auth.app / client.auth.user / client.auth.oauth
//!
//!     Ok(())
//! }
//! ```
//!
//! ### 构建器模式
//!
//! ```rust,no_run
//! use openlark_client::prelude::*;
//! use std::time::Duration;
//!
//! fn main() -> Result<()> {
//!     let _client = Client::builder()
//!         .app_id("your_app_id")
//!         .app_secret("your_app_secret")
//!         .base_url("<https://open.feishu.cn>")
//!         .timeout(Duration::from_secs(30))
//!         .enable_log(true)
//!         .build()?;
//!     Ok(())
//! }
//! ```
//!
//! ### Endpoint 切换
//!
//! OpenLark 默认使用国内飞书 endpoint：<https://open.feishu.cn>。
//! 如果你的应用运行在国际版 Lark，请将 `base_url` 切换为 <https://open.larksuite.com>。
//!
//! ```rust,no_run
//! use openlark_client::prelude::*;
//!
//! fn main() -> Result<()> {
//!     let _client = Client::builder()
//!         .app_id("your_app_id")
//!         .app_secret("your_app_secret")
//!         .base_url("<https://open.larksuite.com>")
//!         .build()?;
//!     Ok(())
//! }
//! ```
//!
//! ### 环境变量配置
//!
//! 设置以下环境变量：
//!
//! ```bash
//! export OPENLARK_APP_ID="your_app_id"
//! export OPENLARK_APP_SECRET="your_app_secret"
//! export OPENLARK_BASE_URL="<https://open.feishu.cn>"  # 可选，国际版请改为 <https://open.larksuite.com>
//! export OPENLARK_TIMEOUT="30"  # 可选，秒
//! export OPENLARK_ENABLE_LOG="true"  # 可选
//! ```
//!
//! ## 功能标志
//!
//! 客户端使用 Rust 功能标志进行模块化编译：
//!
//! ```toml
//! [dependencies]
//! openlark-client = { version = "0.1", features = [
//!     "communication",  # 通讯服务
//!     "hr",           # 人力资源服务
//!     "docs",         # 文档服务
//!     "ai",           # AI 服务
//!     "auth",         # 认证服务
//!     "websocket",    # WebSocket 支持
//! ]}
//! ```
//!
//! ## 服务访问
//!
//! 每个启用功能都提供对应的 meta 链式入口（字段访问）：
//!
//! ```rust,no_run
//! use openlark_client::prelude::*;
//!
//! fn main() -> Result<()> {
//! let client = Client::from_env()?;
//!
//! // 通讯入口（communication feature）
//! #[cfg(feature = "communication")]
//! let _comm = &client.communication;
//!
//! // 文档入口（docs feature）
//! #[cfg(feature = "docs")]
//! let _docs = &client.docs;
//!
//! // 认证入口（auth feature）
//! #[cfg(feature = "auth")]
//! let _auth = &client.auth;
//! Ok(())
//! }
//! ```
//!
//! ## 高级用法
//!
//! ### 自定义配置
//!
//! ```rust,no_run
//! use openlark_client::prelude::*;
//! use std::time::Duration;
//!
//! fn main() -> Result<()> {
//!     let _client = Client::builder()
//!         .app_id("app_id")
//!         .app_secret("app_secret")
//!         .base_url("<https://open.feishu.cn>")
//!         .timeout(Duration::from_secs(60))
//!         .retry_count(3)
//!         .enable_log(true)
//!         .build()?;
//!     Ok(())
//! }
//! ```
//!
//! ## 错误处理
//!
//! 客户端基于 CoreError 提供企业级错误处理，包含详细的错误分析、恢复建议和中文友好的错误消息：
//!
//! ```rust,no_run
//! use openlark_client::prelude::*;
//!
//! match Client::from_env() {
//!     Ok(client) => {
//!         println!("客户端创建成功");
//!         // 使用客户端...
//!     },
//!     Err(error) => {
//!         // 用户友好的错误消息（中文）
//!         eprintln!("❌ {}", error.user_message().unwrap_or("未知错误"));
//!
//!         // 获取错误恢复建议
//!         eprintln!("💡 建议: {}", error.suggestion());
//!
//!         // 获取详细的恢复步骤
//!         for (i, step) in error.recovery_steps().iter().enumerate() {
//!             eprintln!("{}. {}", i + 1, step);
//!         }
//!
//!         // 获取完整的错误分析报告
//!         eprintln!("\n{}", ErrorAnalyzer::new(&error).detailed_report());
//!
//!         // 根据错误类型进行特定处理
//!         if error.is_validation_error() {
//!             eprintln!("请检查配置参数是否正确");
//!         } else if error.is_network_error() {
//!             eprintln!("请检查网络连接并稍后重试");
//!         } else if error.is_auth_error() {
//!             eprintln!("请检查应用凭据是否有效");
//!         }
//!     }
//! }
//! ```
//!
//! ### 错误类型和处理
//!
//! ```rust,no_run
//! use openlark_client::prelude::*;
//!
//! // 捕获和处理特定类型的错误
//! async fn send_message_with_error_handling() -> Result<()> {
//!     let client = Client::from_env()?;
//!
//!     // 单入口：meta 链式字段访问。这里演示“拿到入口 + 挂上错误上下文”的模式。
//!     #[cfg(feature = "communication")]
//!     let _comm = &client.communication;
//!
//!     // 具体 API 调用请使用 openlark-communication 的强类型请求/构建器并在 `.await` 处处理 Result。
//!     Ok(())
//! }
//! ```

// 核心模块
/// 编译期能力目录（Client 字段统一声明，#434–#437 / #471）
pub(crate) mod capability;
pub mod client;
pub mod error;

#[cfg(test)]
mod test_utils;

// meta.Project 维度的 API 调用链（数据源：api_list_export.csv）
// CardKit 由 openlark-cardkit 提供链式调用；openlark-client 仅负责挂载到 Client 上。

// WebSocket 模块（条件编译）
/// WebSocket 客户端模块
///
/// 提供与飞书 WebSocket 服务的实时连接与事件接收。
/// 公开入口：[`ws_client::LarkWsClient`]、[`ws_client::EventDispatcherHandler`]、
/// [`ws_client::EventHandler`]、[`ws_client::CallbackEventHandler`]。
/// typed 事件共 159 个，含 main 原有的 `im.message.receive_v1`，其中 158 个是新增。
/// 新增分布：im 12、contact 13、approval 3、calendar 4、task 4、drive 12、mail 1、
/// hire 12、vc 24、corehr v1 28、corehr v2 45（相加为 158）。
/// 注册入口：[`ws_client::EventDispatcherHandler::register_im_message_receive_v1`]、
/// [`ws_client::EventDispatcherHandler::register_card_action_trigger`]；
/// 域模块见 [`ws_client::im`]、[`ws_client::contact`]、[`ws_client::approval`]、
/// [`ws_client::calendar`]、[`ws_client::task`]、[`ws_client::drive`]、
/// [`ws_client::mail`]、[`ws_client::hire`]、[`ws_client::vc`]、
/// [`ws_client::corehr_v1`]、[`ws_client::corehr_v2`]。
/// 事件串与注册方法对照见 [`ws_client::typed`] 模块文档。
/// `url.preview.get` 仍用 [`ws_client::EventDispatcherHandler::register_callback`]。
#[cfg(feature = "websocket")]
pub mod ws_client;

/// 会话层：归一化入站消息、入站策略、回复和流式更新卡片。
///
/// 不进入 [`crate::prelude`]。已经直接调用 [`crate::ws_client::LarkWsClient::open`] 的代码不经过这里。
#[cfg(feature = "channel")]
pub mod channel;

/// HTTP 事件入站适配器（平台推送到开发者服务器）。
///
/// 与根 crate / `openlark-webhook` 的**出站**自定义机器人 HMAC 不同：本模块做
/// `encrypt_key` 解密、`url_verification` 与入站 `X-Lark-Signature` 校验，并复用
/// [`ws_client::EventDispatcherHandler`] 做事件路由。
#[cfg(feature = "event-http")]
pub mod event_inbound;

// ============================================================================
// 核心类型重新导出
// ============================================================================

// 客户端和配置
pub use client::{Client, ClientBuilder};

// 企业级错误处理系统 - 基于 CoreError
pub use error::{Error, Result};

// 错误扩展功能
pub use error::{
    ClientErrorExt,         // 客户端错误扩展特征
    ErrorAnalyzer,          // 错误分析器
    with_context,           // 上下文错误处理
    with_operation_context, // 操作上下文错误处理
};

// 错误创建便利函数
pub use error::{
    api_error,                 // API错误
    authentication_error,      // 认证错误
    business_error,            // 业务错误
    configuration_error,       // 配置错误
    internal_error,            // 内部错误
    network_error,             // 网络错误
    rate_limit_error,          // 限流错误
    serialization_error,       // 序列化错误
    service_unavailable_error, // 服务不可用错误
    timeout_error,             // 超时错误
    validation_error,          // 验证错误
};

// 注意：legacy_client 已在 v0.15.0 中移除
// 请使用 `Client` 与 `ClientBuilder`
// 迁移指南：https://github.com/foxzool/openlark/blob/main/docs/migration-guide.md

// CardKit meta 调用链
#[cfg(feature = "cardkit")]
pub use openlark_cardkit::CardkitClient;

// 顶层 meta client 类型保留在 `openlark-client` 作为高级入口；
// 普通 SDK 使用者若只是接入业务能力，优先依赖根 crate `openlark`。
#[cfg(feature = "auth")]
pub use client::AuthClient;

#[cfg(feature = "docs")]
pub use openlark_docs::DocsClient;

#[cfg(feature = "communication")]
pub use openlark_communication::CommunicationClient;

#[cfg(feature = "hr")]
pub use openlark_hr::HrClient;

#[cfg(feature = "meeting")]
pub use openlark_meeting::MeetingClient;

// 其他服务（当前未启用但已规划）
//（历史上曾尝试在 openlark-client 内重复实现业务服务包装层，但现已收敛为 meta 单入口。）

// 业务 crate 的 Client 类型导出（统一从源 crate re-export）
#[cfg(feature = "ai")]
pub use openlark_ai::AiClient;

#[cfg(feature = "workflow")]
pub use openlark_workflow::WorkflowClient;

#[cfg(feature = "platform")]
pub use openlark_platform::PlatformClient;

#[cfg(feature = "application")]
pub use openlark_application::ApplicationClient;

#[cfg(feature = "helpdesk")]
pub use openlark_helpdesk::HelpdeskClient;

#[cfg(feature = "mail")]
pub use openlark_mail::MailClient;

#[cfg(feature = "bot")]
pub use openlark_bot::BotClient;

#[cfg(feature = "pay")]
pub use openlark_pay::PayClient;

#[cfg(feature = "analytics")]
pub use openlark_analytics::AnalyticsClient;

#[cfg(feature = "user")]
pub use openlark_user::UserClient;

#[cfg(feature = "security")]
pub use openlark_security::SecurityClient;

// ============================================================================
// Core 系统类型重新导出
// ============================================================================

// 重新导出 openlark-core 核心类型
pub use openlark_core::{SDKResult as CoreResult, config::Config as CoreConfig};

// 错误系统核心类型
pub use openlark_core::error::{CoreError, ErrorCode, ErrorSeverity, ErrorTrait, ErrorType};

// ============================================================================
// 类型别名和便利定义
// ============================================================================

/// 🚨 SDK 结果类型别名（与 Core 系统兼容）
pub type SDKResult<T> = openlark_core::SDKResult<T>;

/// 🚀 预导出模块 - 包含最常用的类型和特征
///
/// 使用预导出可以简化导入，提供一站式类型访问：
///
/// ```rust,no_run
/// use openlark_client::prelude::*;
///
/// fn main() -> Result<()> {
///     let client = Client::from_env()?;
///     #[cfg(feature = "docs")]
///     let _docs = &client.docs;
///     Ok(())
/// }
/// ```
///
/// 说明：
/// - `openlark_client::prelude` 面向直接依赖客户端层的高级调用方
/// - 根 crate `open_lark::prelude` 则保持更小、更稳定的入口面
pub mod prelude {
    // ============================================================================
    // 核心客户端类型
    // ============================================================================

    // 客户端和配置
    pub use crate::{Client, ClientBuilder};

    // 企业级错误处理系统
    pub use crate::{Error, Result};

    // ============================================================================
    // 错误处理扩展
    // ============================================================================

    // 错误扩展特征和分析器
    pub use crate::{
        ClientErrorExt,         // 客户端错误扩展特征
        ErrorAnalyzer,          // 错误分析器
        with_context,           // 上下文错误处理
        with_operation_context, // 操作上下文错误处理
    };

    // 错误创建便利函数
    pub use crate::{
        api_error,                 // API错误
        authentication_error,      // 认证错误
        business_error,            // 业务错误
        configuration_error,       // 配置错误
        internal_error,            // 内部错误
        network_error,             // 网络错误
        rate_limit_error,          // 限流错误
        serialization_error,       // 序列化错误
        service_unavailable_error, // 服务不可用错误
        timeout_error,             // 超时错误
        validation_error,          // 验证错误
    };

    // Core 错误系统类型
    pub use openlark_core::error::{CoreError, ErrorCode, ErrorSeverity, ErrorTrait, ErrorType};

    // meta 风格链式入口（字段链式）
    #[cfg(feature = "cardkit")]
    pub use openlark_cardkit::CardkitClient;

    #[cfg(feature = "auth")]
    pub use crate::AuthClient;

    #[cfg(feature = "docs")]
    pub use openlark_docs::DocsClient;

    #[cfg(feature = "communication")]
    pub use openlark_communication::CommunicationClient;

    #[cfg(feature = "hr")]
    pub use openlark_hr::HrClient;

    #[cfg(feature = "meeting")]
    pub use openlark_meeting::MeetingClient;

    // 其他服务（当前未启用但已规划）
    //（历史上曾尝试在 openlark-client 内重复实现业务服务包装层，但现已收敛为 meta 单入口。）

    #[cfg(feature = "ai")]
    pub use openlark_ai::AiClient;

    #[cfg(feature = "workflow")]
    pub use crate::WorkflowClient;

    #[cfg(feature = "platform")]
    pub use crate::PlatformClient;

    #[cfg(feature = "application")]
    pub use crate::ApplicationClient;

    #[cfg(feature = "helpdesk")]
    pub use crate::HelpdeskClient;

    #[cfg(feature = "mail")]
    pub use crate::MailClient;

    #[cfg(feature = "bot")]
    pub use crate::BotClient;

    #[cfg(feature = "pay")]
    pub use crate::PayClient;

    #[cfg(feature = "analytics")]
    pub use crate::AnalyticsClient;

    #[cfg(feature = "user")]
    pub use crate::UserClient;

    #[cfg(feature = "security")]
    pub use crate::SecurityClient;

    // ============================================================================
    // 便利类型别名
    // ============================================================================
    //（历史上曾尝试在 openlark-client 内重复实现业务服务包装层，但现已收敛为 meta 单入口。）

    // ============================================================================
    // 便利类型别名
    // ============================================================================

    /// 🚨 SDK 结果类型别名（与 Core 系统兼容）
    pub type SDKResult<T> = openlark_core::SDKResult<T>;

    // ============================================================================
    // 常用宏和便利导入
    // ============================================================================

    pub use openlark_core::{SDKResult as CoreResult, config::Config as CoreConfig};
}

/// 🏷️ 库信息
pub mod info {
    /// 库名称
    pub const NAME: &str = "OpenLark Client";
    /// 库版本
    pub const VERSION: &str = env!("CARGO_PKG_VERSION");
    /// 库描述
    pub const DESCRIPTION: &str = env!("CARGO_PKG_DESCRIPTION");
    /// 仓库地址
    pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
}

/// 🔧 实用工具函数
pub mod utils;

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_library_info() {
        assert_ne!(info::NAME, "");
        assert_ne!(info::VERSION, "");
        assert_ne!(info::DESCRIPTION, "");
    }

    #[test]
    fn test_enabled_features() {
        let features = utils::get_enabled_features();
        // auth 功能始终启用
        assert!(features.contains(&"auth"));
    }

    #[test]
    fn test_prelude_reexports() {
        // 确保 prelude 模块正确导出了核心类型
        use prelude::*;

        // 这些导入应该能够工作
        let _builder: ClientBuilder = ClientBuilder::new();

        // 测试配置创建
        let _config = CoreConfig::builder()
            .app_id("test")
            .app_secret("test")
            .build();
    }

    #[test]
    fn test_check_env_config_success() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
            ],
            || {
                let result = utils::check_env_config();
                assert!(result.is_ok());
            },
        );
    }

    #[test]
    fn test_check_env_config_missing_app_id() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", None),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
            ],
            || {
                let result = utils::check_env_config();
                assert!(result.is_err());
            },
        );
    }

    #[test]
    fn test_check_env_config_empty_app_id() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
            ],
            || {
                let result = utils::check_env_config();
                assert!(result.is_err());
            },
        );
    }

    #[test]
    fn test_check_env_config_missing_app_secret() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", None),
            ],
            || {
                let result = utils::check_env_config();
                assert!(result.is_err());
            },
        );
    }

    #[test]
    fn test_check_env_config_empty_app_secret() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("")),
            ],
            || {
                let result = utils::check_env_config();
                assert!(result.is_err());
            },
        );
    }

    #[test]
    fn test_check_env_config_invalid_base_url() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
                ("OPENLARK_BASE_URL", Some("invalid_url")),
            ],
            || {
                let result = utils::check_env_config();
                assert!(result.is_err());
            },
        );
    }

    #[test]
    fn test_check_env_config_valid_base_url() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
                ("OPENLARK_BASE_URL", Some("https://open.feishu.cn")),
            ],
            || {
                let result = utils::check_env_config();
                assert!(result.is_ok());
            },
        );
    }

    #[test]
    fn test_check_env_config_invalid_timeout() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
                ("OPENLARK_TIMEOUT", Some("not_a_number")),
            ],
            || {
                let result = utils::check_env_config();
                assert!(result.is_err());
            },
        );
    }

    #[test]
    fn test_check_env_config_valid_timeout() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
                ("OPENLARK_TIMEOUT", Some("30")),
            ],
            || {
                let result = utils::check_env_config();
                assert!(result.is_ok());
            },
        );
    }

    #[test]
    fn test_create_config_from_env_success() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
                ("OPENLARK_BASE_URL", Some("https://open.feishu.cn")),
            ],
            || {
                let result = utils::create_config_from_env();
                assert!(result.is_ok());
                let config = result.unwrap();
                assert_eq!(config.app_id(), "test_app_id");
                assert_eq!(config.app_secret(), "test_secret");
            },
        );
    }

    #[test]
    fn test_create_config_from_env_uses_canonical_env_interpretation() {
        // 委托 Config::from_env：ENABLE_LOG 用 parse_env_bool（"0"→false），
        // 缺省 enable_log 保持 core 默认 true（不再手写默认 false）。
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
                ("OPENLARK_TIMEOUT", Some("45")),
                ("OPENLARK_ENABLE_LOG", Some("0")),
                ("OPENLARK_RETRY_COUNT", Some("5")),
            ],
            || {
                let config = utils::create_config_from_env().unwrap();
                assert_eq!(
                    config.req_timeout(),
                    Some(std::time::Duration::from_secs(45))
                );
                assert!(!config.enable_log());
                assert_eq!(config.retry_count(), 5);
            },
        );

        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
                ("OPENLARK_ENABLE_LOG", None),
            ],
            || {
                let config = utils::create_config_from_env().unwrap();
                assert!(
                    config.enable_log(),
                    "未设 OPENLARK_ENABLE_LOG 时应为 core 默认 true"
                );
            },
        );
    }

    #[test]
    fn test_create_config_from_env_missing_vars() {
        test_utils::with_env_vars(
            &[("OPENLARK_APP_ID", None), ("OPENLARK_APP_SECRET", None)],
            || {
                let result = utils::create_config_from_env();
                assert!(result.is_err());
            },
        );
    }

    #[test]
    fn test_get_config_summary() {
        let config = openlark_core::config::Config::builder()
            .app_id("test_app_id")
            .app_secret("test_secret_key")
            .base_url("https://open.feishu.cn")
            .req_timeout(std::time::Duration::from_secs(30))
            .build();

        let summary = utils::get_config_summary(&config);
        assert_eq!(summary.app_id, "test_app_id");
        assert!(summary.app_secret_set);
        assert_eq!(summary.base_url, "https://open.feishu.cn");
        assert_eq!(
            summary.req_timeout,
            Some(std::time::Duration::from_secs(30))
        );
    }

    #[test]
    fn test_config_summary_friendly_description() {
        let summary = openlark_core::config::ConfigSummary {
            app_id: "test_app".to_string(),
            app_secret_set: true,
            app_type: openlark_core::constants::AppType::SelfBuild,
            enable_token_cache: true,
            base_url: "https://open.feishu.cn".to_string(),
            allow_custom_base_url: false,
            req_timeout: Some(std::time::Duration::from_secs(30)),
            retry_count: 3,
            enable_log: false,
            header_count: 0,
            max_response_size: 100 * 1024 * 1024,
        };

        let description = summary.friendly_description();
        assert!(description.contains("test_app"));
        assert!(description.contains("open.feishu.cn"));
        assert!(description.contains("30s"));
    }

    #[test]
    fn test_config_summary_friendly_description_no_timeout() {
        let summary = openlark_core::config::ConfigSummary {
            app_id: "test_app".to_string(),
            app_secret_set: true,
            app_type: openlark_core::constants::AppType::SelfBuild,
            enable_token_cache: true,
            base_url: "https://open.feishu.cn".to_string(),
            allow_custom_base_url: false,
            req_timeout: None,
            retry_count: 3,
            enable_log: false,
            header_count: 0,
            max_response_size: 100 * 1024 * 1024,
        };

        let description = summary.friendly_description();
        assert!(description.contains("test_app"));
        assert!(description.contains("None"));
    }

    #[test]
    fn test_validate_feature_dependencies_success() {
        // auth 始终启用，应该没有依赖问题
        let result = utils::validate_feature_dependencies();
        assert!(result.is_ok());
    }

    #[test]
    fn test_diagnose_system_success() {
        test_utils::with_env_vars(
            &[
                ("OPENLARK_APP_ID", Some("test_app_id")),
                ("OPENLARK_APP_SECRET", Some("test_secret")),
            ],
            || {
                let diagnostics = utils::diagnose_system();
                let status = diagnostics.env_config_status.as_str();
                assert!(status.contains("✅"));
                assert!(status.contains("❌") || status.contains("✅"));
                assert!(diagnostics.feature_deps_status.contains("✅"));
                assert!(!diagnostics.enabled_features.is_empty());
            },
        );
    }

    #[test]
    fn unit67_diagnose_system_records_missing_env() {
        test_utils::with_env_vars(
            &[("OPENLARK_APP_ID", None), ("OPENLARK_APP_SECRET", None)],
            || {
                let diagnostics = utils::diagnose_system();
                assert!(diagnostics.env_config_status.contains("❌"));
                assert!(diagnostics.has_critical_issues());
                assert!(
                    diagnostics
                        .issues
                        .iter()
                        .any(|issue| issue.category.contains("环境变量"))
                );
            },
        );
    }

    #[test]
    fn test_system_diagnostics_new() {
        let diagnostics = utils::SystemDiagnostics::new();
        assert_eq!(diagnostics.env_config_status, "未检查");
        assert_eq!(diagnostics.feature_deps_status, "未检查");
        assert!(diagnostics.enabled_features.is_empty());
        assert!(diagnostics.issues.is_empty());
    }

    #[test]
    fn test_system_diagnostics_add_issue() {
        let mut diagnostics = utils::SystemDiagnostics::new();
        diagnostics.add_issue("测试类别", "测试描述");
        assert_eq!(diagnostics.issues.len(), 1);
        assert_eq!(diagnostics.issues[0].category, "测试类别");
        assert_eq!(diagnostics.issues[0].description, "测试描述");
    }

    #[test]
    fn test_system_diagnostics_health_summary_healthy() {
        let diagnostics = utils::SystemDiagnostics::new();
        let summary = diagnostics.health_summary();
        assert!(summary.contains("🟢"));
        assert!(summary.contains("健康"));
    }

    #[test]
    fn test_system_diagnostics_health_summary_with_issues() {
        let mut diagnostics = utils::SystemDiagnostics::new();
        diagnostics.add_issue("测试类别", "测试描述");
        let summary = diagnostics.health_summary();
        assert!(summary.contains("🟡"));
        assert!(summary.contains("1"));
    }

    #[test]
    fn test_system_diagnostics_has_critical_issues_true() {
        let mut diagnostics = utils::SystemDiagnostics::new();
        diagnostics.add_issue("环境变量", "配置错误");
        assert!(diagnostics.has_critical_issues());
    }

    #[test]
    fn test_system_diagnostics_has_critical_issues_false() {
        let mut diagnostics = utils::SystemDiagnostics::new();
        diagnostics.add_issue("其他问题", "一般错误");
        assert!(!diagnostics.has_critical_issues());
    }

    #[test]
    fn test_system_diagnostics_default() {
        let diagnostics: utils::SystemDiagnostics = Default::default();
        assert_eq!(diagnostics.env_config_status, "未检查");
    }

    #[test]
    fn test_diagnostic_issue_clone() {
        let issue = utils::DiagnosticIssue {
            category: "测试".to_string(),
            description: "描述".to_string(),
        };
        let cloned = issue.clone();
        assert_eq!(cloned.category, "测试");
        assert_eq!(cloned.description, "描述");
    }

    #[test]
    fn unit58_env_restore_rewrites_previous_value() {
        // 先写入旧值，再让 helper 在 Drop 时走 Some 恢复分支。
        // Test helpers serialize env access behind ENV_LOCK.
        unsafe { std::env::set_var("OPENLARK_UNIT58_RESTORE", "seed") };
        test_utils::with_env_vars(&[("OPENLARK_UNIT58_RESTORE", Some("inner"))], || {
            assert_eq!(
                std::env::var("OPENLARK_UNIT58_RESTORE").as_deref(),
                Ok("inner")
            );
        });
        assert_eq!(
            std::env::var("OPENLARK_UNIT58_RESTORE").as_deref(),
            Ok("seed")
        );
        unsafe { std::env::remove_var("OPENLARK_UNIT58_RESTORE") };
    }
}
