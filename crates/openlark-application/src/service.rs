use openlark_core::config::Config;
use std::sync::Arc;

/// ApplicationService：应用管理服务的统一入口
///
/// 提供对应用 API v1/v5/v6/v7 与工作台（workplace）的访问能力，各版本经独立 feature 门控。
#[derive(Clone)]
pub struct ApplicationService {
    // reserved：所有版本 feature 关闭时无读取者（--no-default-features）；_config 前缀兜底 dead_code
    _config: Arc<Config>,
}

impl ApplicationService {
    /// 创建新的应用管理服务实例。
    pub fn new(config: Config) -> Self {
        Self {
            _config: Arc::new(config),
        }
    }

    /// 访问 v1 版本应用 API。
    #[cfg(feature = "v1")]
    pub fn v1(&self) -> crate::application::application::v1::ApplicationV1 {
        crate::application::application::v1::ApplicationV1::new(self._config.clone())
    }

    /// 访问 v5 版本应用 API。
    #[cfg(feature = "v5")]
    pub fn v5(&self) -> crate::application::application::v5::ApplicationV5 {
        crate::application::application::v5::ApplicationV5::new(self._config.clone())
    }

    /// 访问 v6 版本应用 API。
    #[cfg(feature = "v6")]
    pub fn v6(&self) -> crate::application::application::v6::ApplicationV6 {
        crate::application::application::v6::ApplicationV6::new(self._config.clone())
    }

    /// 访问 v7 版本应用 API。
    #[cfg(feature = "v7")]
    pub fn v7(&self) -> crate::application::application::v7::ApplicationV7 {
        crate::application::application::v7::ApplicationV7::new(self._config.clone())
    }

    /// 访问工作台（workplace）API（仅 v1，直接返回 WorkplaceV1，不引入单版本中间层）。
    #[cfg(feature = "workplace")]
    pub fn workplace(&self) -> crate::workplace::workplace::v1::WorkplaceV1 {
        crate::workplace::workplace::v1::WorkplaceV1::new(self._config.clone())
    }
}

#[cfg(test)]
mod offline_forty_first_unit {
    use super::*;

    #[test]
    fn offline_application_service_accessors() {
        let service =
            ApplicationService::new(Config::builder().app_id("ci").app_secret("ci").build());
        #[cfg(feature = "v1")]
        let _ = service.v1();
        #[cfg(feature = "v5")]
        let _ = service.v5();
        #[cfg(feature = "v6")]
        let _ = service.v6();
        #[cfg(feature = "v7")]
        let _ = service.v7();
        #[cfg(feature = "workplace")]
        let _ = service.workplace();
        #[cfg(not(any(
            feature = "v1",
            feature = "v5",
            feature = "v6",
            feature = "v7",
            feature = "workplace"
        )))]
        let _ = &service;
    }
}
