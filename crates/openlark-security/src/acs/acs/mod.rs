//! 访问控制系统 (ACS) - Project
//!
//! 智能门禁访问控制系统，提供用户、设备、权限和访客管理功能。
//!
//! 访问控制系统 (ACS) 使用 canonical `openlark_core::Config`（owned）。
//! 历史从 SecurityConfig + 原始 reqwest 的迁移已完成；现统一走 core Transport。

use openlark_core::config::Config;

/// ACS 项目服务
#[derive(Debug)]
pub struct AcsProject {
    config: Config,
    v1: AcsV1Service,
}

impl Clone for AcsProject {
    fn clone(&self) -> Self {
        // 重建即可（内部只持 Config）
        Self::new(self.config.clone())
    }
}

impl AcsProject {
    /// 创建新的 ACS 项目实例（仅供 [`crate::SecurityClient`] 组装）。
    pub(crate) fn new(config: Config) -> Self {
        Self {
            v1: AcsV1Service::new(config.clone()),
            config,
        }
    }

    /// 获取 v1 版本服务
    pub fn v1(&self) -> &AcsV1Service {
        &self.v1
    }

    /// 获取配置信息
    pub fn config(&self) -> &Config {
        &self.config
    }
}

/// ACS v1 版本服务
///
/// 迁移已完成：当前提供全部 6 个资源 Service：
/// users / user_faces / devices / rule_external / visitors / access_records
/// （+ `client_device`、`face` 便捷方法）。
#[derive(Debug)]
pub struct AcsV1Service {
    users: crate::acs::acs::v1::users::UsersService,
    user_faces: crate::acs::acs::v1::user_faces::UserFacesService,
    devices: crate::acs::acs::v1::devices::DevicesService,
    rule_external: crate::acs::acs::v1::rule_external::RuleExternalService,
    visitors: crate::acs::acs::v1::visitors::VisitorsService,
    access_records: crate::acs::acs::v1::access_records::AccessRecordsService,
    config: Config,
}

impl AcsV1Service {
    /// 创建新的 v1 服务实例
    pub fn new(config: Config) -> Self {
        Self {
            users: crate::acs::acs::v1::users::UsersService::new(config.clone()),
            user_faces: crate::acs::acs::v1::user_faces::UserFacesService::new(config.clone()),
            devices: crate::acs::acs::v1::devices::DevicesService::new(config.clone()),
            rule_external: crate::acs::acs::v1::rule_external::RuleExternalService::new(
                config.clone(),
            ),
            visitors: crate::acs::acs::v1::visitors::VisitorsService::new(config.clone()),
            access_records: crate::acs::acs::v1::access_records::AccessRecordsService::new(
                config.clone(),
            ),
            config,
        }
    }

    /// 获取用户管理服务
    pub fn users(&self) -> &crate::acs::acs::v1::users::UsersService {
        &self.users
    }

    /// 获取人脸管理服务（用户人脸，`/users/{user_id}/face`）
    pub fn user_faces(&self) -> &crate::acs::acs::v1::user_faces::UserFacesService {
        &self.user_faces
    }

    /// 获取设备管理服务
    pub fn devices(&self) -> &crate::acs::acs::v1::devices::DevicesService {
        &self.devices
    }

    /// 获取权限规则管理服务
    pub fn rule_external(&self) -> &crate::acs::acs::v1::rule_external::RuleExternalService {
        &self.rule_external
    }

    /// 获取访客管理服务
    pub fn visitors(&self) -> &crate::acs::acs::v1::visitors::VisitorsService {
        &self.visitors
    }

    /// 获取访问记录服务
    pub fn access_records(&self) -> &crate::acs::acs::v1::access_records::AccessRecordsService {
        &self.access_records
    }

    /// 人脸资源便捷方法（独立的人脸资源 `/acs/v1/faces/{face_id}`，
    /// 区别于用户人脸 `user_faces()`）。
    pub fn face(&self) -> FaceAccessors {
        FaceAccessors {
            config: self.config.clone(),
        }
    }

    /// 获取客户端设备认证信息（便捷方法，直接返回请求构建器）。
    pub fn client_device(
        &self,
        device_id: impl Into<String>,
    ) -> crate::acs::acs::v1::client_device::get::GetClientDeviceRequest {
        crate::acs::acs::v1::client_device::get::GetClientDeviceRequest::new(
            self.config.clone(),
            device_id,
        )
    }
}

// v1 模块
pub mod v1;

/// 人脸资源访问器（独立的人脸资源，`/acs/v1/faces`）。
///
/// 由 [`AcsV1Service::face()`] 返回，提供 `get`/`create`/`delete` 端点构建器。
#[derive(Debug, Clone)]
pub struct FaceAccessors {
    config: Config,
}

impl FaceAccessors {
    /// 获取人脸信息。
    pub fn get(
        &self,
        face_id: impl Into<String>,
    ) -> crate::acs::acs::v1::face::get::FaceGetRequest {
        crate::acs::acs::v1::face::get::FaceGetRequest::new(self.config.clone(), face_id)
    }

    /// 创建人脸。
    pub fn create(&self) -> crate::acs::acs::v1::face::create::FaceCreateRequest {
        crate::acs::acs::v1::face::create::FaceCreateRequest::new(self.config.clone())
    }

    /// 删除人脸。
    pub fn delete(
        &self,
        face_id: impl Into<String>,
    ) -> crate::acs::acs::v1::face::delete::FaceDeleteRequest {
        crate::acs::acs::v1::face::delete::FaceDeleteRequest::new(self.config.clone(), face_id)
    }
}

#[cfg(test)]
mod offline_thirteenth_unit {
    use super::*;

    #[test]
    fn offline_acs_accessors_are_wired() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        let project = AcsProject::new(config);
        let cloned = project.clone();
        assert_eq!(cloned.config().app_id(), "ci_app_id");
        let v1 = project.v1();
        let _ = v1.users().get("u1");
        let _ = v1.users().list();
        let _ = v1.users().patch("u1");
        let _ = v1.users().create();
        let _ = v1.users().delete("u1");
        let _ = v1.user_faces().get("u1");
        let _ = v1.user_faces().update("u1");
        let _ = v1.devices().get("d1");
        let _ = v1.devices().list();
        let _ = v1.devices().create();
        let _ = v1.devices().update("d1");
        let _ = v1.devices().delete("d1");
        let _ = v1.devices().approve("d1");
        let _ = v1.devices().query("d1");
        let _ = v1.rule_external().create();
        let _ = v1.rule_external().get("d1");
        let _ = v1.rule_external().delete("r1");
        let _ = v1.rule_external().device_bind();
        let _ = v1.visitors().create();
        let _ = v1.visitors().delete("v1");
        let _ = v1.access_records().list(1, 2);
        let _ = v1.access_records().get_access_photo("rec1");
        let _ = v1.face().get("f1");
        let _ = v1.face().create();
        let _ = v1.face().delete("f1");
        let _ = v1.client_device("d1");
        let service = AcsV1Service::new(project.config().clone());
        let _ = service.users().list();
    }
}
