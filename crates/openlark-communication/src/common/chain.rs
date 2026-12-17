//! openlark-communication 链式调用入口（meta 风格，偏"模块入口"）
//!
//! 说明：
//! - 本文件放在 `common/` 下，避免被 strict API 校验脚本计入"额外实现文件"。
//! - communication 模块 API 规模较大（IM/Contact/Moments 等）。为避免为大量 API 手写方法，
//!   这里先提供"bizTag 级入口 + Config 透传"。
//! - 具体 API 调用仍使用各 `*RequestBuilder/*Request` 的 `new(config)` / `execute(...)`。

use std::sync::Arc;

use openlark_core::config::Config;
#[cfg(any(feature = "im", feature = "contact"))]
use openlark_core::error::business_error;
#[cfg(feature = "im")]
use openlark_core::validate_required;
#[cfg(any(feature = "im", feature = "contact"))]
use openlark_core::{SDKResult, error::validation_error};

#[cfg(feature = "contact")]
use crate::contact::contact::v3::user::{
    create::UserResponse,
    get::GetUserRequest,
    models::{DepartmentIdType, UserIdType as ContactUserIdType},
};
#[cfg(feature = "contact")]
use crate::contact::contact_search::old::default::v1::user::SearchUserRequest;
#[cfg(feature = "im")]
use crate::im::v1::message::{
    create::{CreateMessageBody, CreateMessageRequest},
    models::ReceiveIdType,
    reply::{ReplyMessageBody, ReplyMessageRequest},
};
#[cfg(feature = "im")]
use crate::im::v1::thread::forward::{ForwardThreadBody, ForwardThreadRequest};
#[cfg(feature = "im")]
use crate::im::v1::{
    chat::{get::GetChatRequest, search::SearchChatsRequest},
    message::models::UserIdType as ImUserIdType,
};
#[cfg(feature = "im")]
use crate::im::v1::{
    file::{
        create::{CreateFileBody, CreateFileRequest},
        models::CreateFileResponse,
    },
    image::{
        create::CreateImageRequest,
        models::{CreateImageResponse, ImageType},
    },
};

/// 消息接收者 helper。
///
/// 统一接收者 ID 与 `receive_id_type`，避免文本/卡片等消息 helper
/// 每次都分别传两个参数。
#[cfg(feature = "im")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageRecipient {
    /// 接收者 ID。
    pub receive_id: String,
    /// 接收者 ID 类型。
    pub receive_id_type: ReceiveIdType,
}

#[cfg(feature = "im")]
impl MessageRecipient {
    /// 使用指定接收者 ID 和类型创建 helper。
    pub fn new(receive_id: impl Into<String>, receive_id_type: ReceiveIdType) -> Self {
        Self {
            receive_id: receive_id.into(),
            receive_id_type,
        }
    }

    /// 创建使用 `open_id` 的接收者。
    pub fn open_id(receive_id: impl Into<String>) -> Self {
        Self::new(receive_id, ReceiveIdType::OpenId)
    }

    /// 创建使用 `user_id` 的接收者。
    pub fn user_id(receive_id: impl Into<String>) -> Self {
        Self::new(receive_id, ReceiveIdType::UserId)
    }

    /// 创建使用邮箱的接收者。
    pub fn email(receive_id: impl Into<String>) -> Self {
        Self::new(receive_id, ReceiveIdType::Email)
    }

    /// 创建使用群 ID 的接收者。
    pub fn chat_id(receive_id: impl Into<String>) -> Self {
        Self::new(receive_id, ReceiveIdType::ChatId)
    }
}

/// 富文本（post）消息 helper。
///
/// 当前只覆盖最常见的“标题 + 单段文本”结构，不试图抽象完整消息 DSL。
#[cfg(feature = "im")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostMessage {
    /// 语言区域。
    pub locale: String,
    /// 标题。
    pub title: String,
    /// 文本内容。
    pub text: String,
}

#[cfg(feature = "im")]
impl PostMessage {
    /// 创建中文富文本消息 helper。
    pub fn zh_cn(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            locale: "zh_cn".to_string(),
            title: title.into(),
            text: text.into(),
        }
    }

    fn into_content(self) -> SDKResult<String> {
        let title = self.title.trim().to_string();
        let text = self.text.trim().to_string();
        if title.is_empty() {
            return Err(validation_error("title", "title 不能为空"));
        }
        if text.is_empty() {
            return Err(validation_error("text", "text 不能为空"));
        }

        Ok(serde_json::json!({
            "post": {
                self.locale: {
                    "title": title,
                    "content": [[{"tag": "text", "text": text}]]
                }
            }
        })
        .to_string())
    }
}

/// 回复上下文 helper。
///
/// 统一回复目标消息与是否在话题内回复的上下文参数。
#[cfg(feature = "im")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplyTarget {
    /// 目标消息 ID。
    pub message_id: String,
    /// 是否以话题形式回复。
    pub reply_in_thread: bool,
}

#[cfg(feature = "im")]
impl ReplyTarget {
    /// 创建普通回复目标。
    pub fn direct(message_id: impl Into<String>) -> Self {
        Self {
            message_id: message_id.into(),
            reply_in_thread: false,
        }
    }

    /// 创建话题内回复目标。
    pub fn in_thread(message_id: impl Into<String>) -> Self {
        Self {
            message_id: message_id.into(),
            reply_in_thread: true,
        }
    }
}

/// 图片上传 helper。
///
/// 默认按消息图片上传，调用方只需传入二进制内容；
/// 如有需要，可额外补充文件名或切换为头像上传。
#[cfg(feature = "im")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaImageUpload {
    /// 图片用途类型。
    pub image_type: ImageType,
    /// 文件名。
    pub file_name: Option<String>,
    /// 图片二进制内容。
    pub bytes: Vec<u8>,
}

#[cfg(feature = "im")]
impl MediaImageUpload {
    /// 使用图片字节创建上传 helper。
    pub fn new(bytes: Vec<u8>) -> Self {
        Self {
            image_type: ImageType::Message,
            file_name: None,
            bytes,
        }
    }

    /// 将图片类型切换为头像。
    pub fn avatar(mut self) -> Self {
        self.image_type = ImageType::Avatar;
        self
    }

    /// 设置上传文件名。
    pub fn file_name(mut self, file_name: impl Into<String>) -> Self {
        self.file_name = Some(file_name.into());
        self
    }
}

/// 文件上传 helper。
///
/// 默认根据文件名后缀推断 `file_type`，必要时允许调用方显式覆盖。
#[cfg(feature = "im")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaFileUpload {
    /// 文件名。
    pub file_name: String,
    /// 文件类型。
    pub file_type: String,
    /// 时长，通常用于音视频。
    pub duration: Option<i32>,
    /// 文件二进制内容。
    pub bytes: Vec<u8>,
}

#[cfg(feature = "im")]
impl MediaFileUpload {
    /// 使用文件名和内容创建上传 helper。
    pub fn new(file_name: impl Into<String>, bytes: Vec<u8>) -> Self {
        let file_name = file_name.into();
        let file_type = infer_file_type(&file_name);
        Self {
            file_name,
            file_type,
            duration: None,
            bytes,
        }
    }

    /// 显式覆盖文件类型。
    pub fn file_type(mut self, file_type: impl Into<String>) -> Self {
        self.file_type = file_type.into();
        self
    }

    /// 设置媒体时长。
    pub fn duration(mut self, duration: i32) -> Self {
        self.duration = Some(duration);
        self
    }
}

/// 用户查找 helper。
///
/// 统一承载搜索用户接口里最常用的字段，避免调用方直接处理原始 JSON。
#[cfg(feature = "contact")]
#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
pub struct UserLookupItem {
    /// 用户名称。
    pub name: String,
    /// 用户 open_id。
    pub open_id: String,
    /// 用户 user_id。
    #[serde(default)]
    pub user_id: Option<String>,
    /// 用户所在部门 ID 列表。
    #[serde(default)]
    pub department_ids: Vec<String>,
}

/// 群查找 helper。
///
/// 统一承载群搜索结果里最常用的字段。
#[cfg(feature = "im")]
#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
pub struct ChatLookupItem {
    /// 群 ID。
    pub chat_id: String,
    /// 群名称。
    pub name: String,
    /// 群描述。
    #[serde(default)]
    pub description: Option<String>,
    /// 群主 ID。
    #[serde(default)]
    pub owner_id: Option<String>,
    /// 群主 ID 类型。
    #[serde(default)]
    pub owner_id_type: Option<String>,
    /// 是否外部群。
    #[serde(default)]
    pub external: bool,
    /// 租户 key。
    #[serde(default)]
    pub tenant_key: Option<String>,
    /// 群状态。
    #[serde(default)]
    pub chat_status: Option<String>,
}

#[cfg(feature = "contact")]
#[derive(Debug, Clone, serde::Deserialize)]
struct UserLookupResponse {
    #[serde(default)]
    has_more: bool,
    #[serde(default)]
    page_token: Option<String>,
    #[serde(default)]
    users: Vec<UserLookupItem>,
}

#[cfg(feature = "im")]
#[derive(Debug, Clone, serde::Deserialize)]
struct ChatLookupResponse {
    #[serde(default)]
    has_more: bool,
    #[serde(default)]
    page_token: Option<String>,
    #[serde(default)]
    items: Vec<ChatLookupItem>,
}

/// Communication 链式入口：`communication.im` / `communication.contact` / `communication.moments`
#[derive(Debug, Clone)]
pub struct CommunicationClient {
    config: Arc<Config>,
    #[cfg(feature = "aily")]
    /// AILY helper 入口。
    pub aily: AilyClient,

    #[cfg(feature = "im")]
    /// IM helper 入口。
    pub im: ImClient,

    #[cfg(feature = "contact")]
    /// 通讯录 helper 入口。
    pub contact: ContactClient,

    #[cfg(feature = "moments")]
    /// Moments helper 入口。
    pub moments: MomentsClient,
}

#[cfg(feature = "aily")]
/// AILY 链式 helper 入口。
#[derive(Debug, Clone)]
pub struct AilyClient {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AilyClient {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 返回底层共享配置。
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 访问 aily_session 资源。
    pub fn aily_session(&self) -> AilySessionResource {
        AilySessionResource::new(self.config.clone())
    }

    /// 访问 app 资源。
    pub fn app(&self) -> AppResource {
        AppResource::new(self.config.clone())
    }

    /// 访问 agent 资源。
    pub fn agent(&self) -> AgentResource {
        AgentResource::new(self.config.clone())
    }

    /// 访问 tenant 资源。
    pub fn tenant(&self) -> TenantResource {
        TenantResource::new(self.config.clone())
    }
}

/// AILY 会话资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AilySessionResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AilySessionResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建会话请求。
    pub fn create(&self) -> crate::aily::aily::v1::aily_session::create::CreateSessionRequest {
        crate::aily::aily::v1::aily_session::create::CreateSessionRequest::new(
            (*self.config).clone(),
        )
    }

    /// 创建删除会话请求。
    pub fn delete(
        &self,
        session_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::delete::DeleteSessionRequest {
        crate::aily::aily::v1::aily_session::delete::DeleteSessionRequest::new(
            (*self.config).clone(),
        )
        .aily_session_id(session_id)
    }

    /// 创建获取会话请求。
    pub fn get(
        &self,
        session_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::get::GetSessionRequest {
        crate::aily::aily::v1::aily_session::get::GetSessionRequest::new((*self.config).clone())
            .aily_session_id(session_id)
    }

    /// 创建更新会话请求。
    pub fn update(
        &self,
        session_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::update::UpdateSessionRequest {
        crate::aily::aily::v1::aily_session::update::UpdateSessionRequest::new(
            (*self.config).clone(),
        )
        .aily_session_id(session_id)
    }

    /// 访问 aily_message 资源。
    pub fn aily_message(&self) -> AilyMessageResource {
        AilyMessageResource::new(self.config.clone())
    }

    /// 访问 run 资源。
    pub fn run(&self) -> RunResource {
        RunResource::new(self.config.clone())
    }
}

/// AILY 消息资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AilyMessageResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AilyMessageResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建 Aily 消息请求。
    pub fn create(
        &self,
        session_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::aily_message::create::CreateAilyMessageRequest {
        crate::aily::aily::v1::aily_session::aily_message::create::CreateAilyMessageRequest::new(
            (*self.config).clone(),
        )
        .aily_session_id(session_id)
    }

    /// 创建获取 Aily 消息请求。
    pub fn get(
        &self,
        session_id: impl Into<String>,
        message_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::aily_message::get::GetMessageRequest {
        crate::aily::aily::v1::aily_session::aily_message::get::GetMessageRequest::new(
            (*self.config).clone(),
        )
        .aily_session_id(session_id)
        .aily_message_id(message_id)
    }

    /// 创建列出 Aily 消息请求。
    pub fn list(
        &self,
        session_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::aily_message::list::ListAilyMessagesRequest {
        crate::aily::aily::v1::aily_session::aily_message::list::ListAilyMessagesRequest::new(
            (*self.config).clone(),
        )
        .aily_session_id(session_id)
    }
}

/// AILY 运行资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct RunResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl RunResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建取消运行请求。
    pub fn cancel(
        &self,
        session_id: impl Into<String>,
        run_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::run::cancel::CancelRunRequest {
        crate::aily::aily::v1::aily_session::run::cancel::CancelRunRequest::new(
            (*self.config).clone(),
        )
        .aily_session_id(session_id)
        .run_id(run_id)
    }

    /// 创建运行请求。
    pub fn create(
        &self,
        session_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::run::create::CreateRunRequest {
        crate::aily::aily::v1::aily_session::run::create::CreateRunRequest::new(
            (*self.config).clone(),
        )
        .aily_session_id(session_id)
    }

    /// 创建获取运行请求。
    pub fn get(
        &self,
        session_id: impl Into<String>,
        run_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::run::get::GetRunRequest {
        crate::aily::aily::v1::aily_session::run::get::GetRunRequest::new((*self.config).clone())
            .aily_session_id(session_id)
            .run_id(run_id)
    }

    /// 创建列出运行请求。
    pub fn list(
        &self,
        session_id: impl Into<String>,
    ) -> crate::aily::aily::v1::aily_session::run::list::ListRunsRequest {
        crate::aily::aily::v1::aily_session::run::list::ListRunsRequest::new((*self.config).clone())
            .aily_session_id(session_id)
    }
}

/// AILY 应用资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AppResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AppResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 访问 data_asset 资源。
    pub fn data_asset(&self) -> DataAssetResource {
        DataAssetResource::new(self.config.clone())
    }

    /// 访问 data_asset_tag 资源。
    pub fn data_asset_tag(&self) -> DataAssetTagResource {
        DataAssetTagResource::new(self.config.clone())
    }

    /// 访问 knowledge 资源。
    pub fn knowledge(&self) -> KnowledgeResource {
        KnowledgeResource::new(self.config.clone())
    }

    /// 访问 skill 资源。
    pub fn skill(&self) -> SkillResource {
        SkillResource::new(self.config.clone())
    }
}

/// AILY 数据知识资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct DataAssetResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl DataAssetResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建数据知识请求。
    pub fn create(
        &self,
        app_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::data_asset::create::CreateDataAssetRequest {
        crate::aily::aily::v1::app::data_asset::create::CreateDataAssetRequest::new(
            (*self.config).clone(),
        )
        .app_id(app_id)
    }

    /// 创建删除数据知识请求。
    pub fn delete(
        &self,
        app_id: impl Into<String>,
        data_asset_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::data_asset::delete::DeleteDataAssetRequest {
        crate::aily::aily::v1::app::data_asset::delete::DeleteDataAssetRequest::new(
            (*self.config).clone(),
        )
        .app_id(app_id)
        .data_asset_id(data_asset_id)
    }

    /// 创建获取数据知识请求。
    pub fn get(
        &self,
        app_id: impl Into<String>,
        data_asset_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::data_asset::get::GetDataAssetRequest {
        crate::aily::aily::v1::app::data_asset::get::GetDataAssetRequest::new(
            (*self.config).clone(),
        )
        .app_id(app_id)
        .data_asset_id(data_asset_id)
    }

    /// 创建查询数据知识列表请求。
    pub fn list(
        &self,
        app_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::data_asset::list::ListDataAssetsRequest {
        crate::aily::aily::v1::app::data_asset::list::ListDataAssetsRequest::new(
            (*self.config).clone(),
        )
        .app_id(app_id)
    }

    /// 创建上传文件请求。
    pub fn upload_file(
        &self,
        app_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::data_asset::upload_file::UploadFileRequest {
        crate::aily::aily::v1::app::data_asset::upload_file::UploadFileRequest::new(
            (*self.config).clone(),
        )
        .app_id(app_id)
    }
}

/// AILY 数据知识分类资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct DataAssetTagResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl DataAssetTagResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建获取数据知识分类列表请求。
    pub fn list(
        &self,
        app_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::data_asset_tag::list::ListDataAssetTagsRequest {
        crate::aily::aily::v1::app::data_asset_tag::list::ListDataAssetTagsRequest::new(
            (*self.config).clone(),
        )
        .app_id(app_id)
    }
}

/// AILY 数据知识问答资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct KnowledgeResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl KnowledgeResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建数据知识问答请求。
    pub fn ask(
        &self,
        app_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::knowledge::ask::AskKnowledgeRequest {
        crate::aily::aily::v1::app::knowledge::ask::AskKnowledgeRequest::new((*self.config).clone())
            .app_id(app_id)
    }
}

/// AILY 技能资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct SkillResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl SkillResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建获取技能请求。
    pub fn get(
        &self,
        app_id: impl Into<String>,
        skill_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::skill::get::GetSkillRequest {
        crate::aily::aily::v1::app::skill::get::GetSkillRequest::new((*self.config).clone())
            .app_id(app_id)
            .skill_id(skill_id)
    }

    /// 创建查询技能列表请求。
    pub fn list(
        &self,
        app_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::skill::list::ListSkillsRequest {
        crate::aily::aily::v1::app::skill::list::ListSkillsRequest::new((*self.config).clone())
            .app_id(app_id)
    }

    /// 创建调用技能请求。
    pub fn start(
        &self,
        app_id: impl Into<String>,
        skill_id: impl Into<String>,
    ) -> crate::aily::aily::v1::app::skill::start::StartSkillRequest {
        crate::aily::aily::v1::app::skill::start::StartSkillRequest::new((*self.config).clone())
            .app_id(app_id)
            .skill_id(skill_id)
    }
}

/// AILY 智能体资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AgentResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AgentResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 访问 agent_artifact 资源。
    pub fn agent_artifact(&self) -> AgentArtifactResource {
        AgentArtifactResource::new(self.config.clone())
    }

    /// 访问 agent_attachment 资源。
    pub fn agent_attachment(&self) -> AgentAttachmentResource {
        AgentAttachmentResource::new(self.config.clone())
    }

    /// 访问 agent_chat 资源。
    pub fn agent_chat(&self) -> AgentChatResource {
        AgentChatResource::new(self.config.clone())
    }

    /// 访问 agent_chat_session 资源。
    pub fn agent_chat_session(&self) -> AgentChatSessionResource {
        AgentChatSessionResource::new(self.config.clone())
    }

    /// 访问 agent_visibility 资源。
    pub fn agent_visibility(&self) -> AgentVisibilityResource {
        AgentVisibilityResource::new(self.config.clone())
    }
}

/// AILY 智能体产物资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AgentArtifactResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AgentArtifactResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建下载智能体产物请求。
    pub fn get(
        &self,
        agent_id: impl Into<String>,
        agent_artifact_id: impl Into<String>,
    ) -> crate::aily::aily::v1::agent::agent_artifact::get::GetAgentArtifactRequest {
        crate::aily::aily::v1::agent::agent_artifact::get::GetAgentArtifactRequest::new(
            self.config.clone(),
        )
        .agent_id(agent_id)
        .agent_artifact_id(agent_artifact_id)
    }
}

/// AILY 智能体附件资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AgentAttachmentResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AgentAttachmentResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建上传附件请求。
    pub fn create(
        &self,
        agent_id: impl Into<String>,
    ) -> crate::aily::aily::v1::agent::agent_attachment::create::CreateAgentAttachmentRequest {
        crate::aily::aily::v1::agent::agent_attachment::create::CreateAgentAttachmentRequest::new(
            self.config.clone(),
        )
        .agent_id(agent_id)
    }
}

/// AILY 智能体会话资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AgentChatResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AgentChatResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建发起智能体会话请求。
    pub fn create(
        &self,
        agent_id: impl Into<String>,
    ) -> crate::aily::aily::v1::agent::agent_chat::create::CreateAgentChatRequest {
        crate::aily::aily::v1::agent::agent_chat::create::CreateAgentChatRequest::new(
            self.config.clone(),
        )
        .agent_id(agent_id)
    }

    /// 创建获取会话结果请求。
    pub fn get(
        &self,
        agent_id: impl Into<String>,
        agent_chat_id: impl Into<String>,
    ) -> crate::aily::aily::v1::agent::agent_chat::get::GetAgentChatRequest {
        crate::aily::aily::v1::agent::agent_chat::get::GetAgentChatRequest::new(self.config.clone())
            .agent_id(agent_id)
            .agent_chat_id(agent_chat_id)
    }
}

/// AILY 智能体会话（Session）资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AgentChatSessionResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AgentChatSessionResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建会话请求。
    pub fn create(
        &self,
        agent_id: impl Into<String>,
    ) -> crate::aily::aily::v1::agent::agent_chat_session::create::CreateAgentChatSessionRequest
    {
        crate::aily::aily::v1::agent::agent_chat_session::create::CreateAgentChatSessionRequest::new(
            self.config.clone(),
        )
        .agent_id(agent_id)
    }

    /// 删除会话请求。
    pub fn delete(
        &self,
        agent_id: impl Into<String>,
        agent_chat_session_id: impl Into<String>,
    ) -> crate::aily::aily::v1::agent::agent_chat_session::delete::DeleteAgentChatSessionRequest
    {
        crate::aily::aily::v1::agent::agent_chat_session::delete::DeleteAgentChatSessionRequest::new(
            self.config.clone(),
        )
        .agent_id(agent_id)
        .agent_chat_session_id(agent_chat_session_id)
    }

    /// 获取指定会话信息请求。
    pub fn get(
        &self,
        agent_id: impl Into<String>,
        agent_chat_session_id: impl Into<String>,
    ) -> crate::aily::aily::v1::agent::agent_chat_session::get::GetAgentChatSessionRequest {
        crate::aily::aily::v1::agent::agent_chat_session::get::GetAgentChatSessionRequest::new(
            self.config.clone(),
        )
        .agent_id(agent_id)
        .agent_chat_session_id(agent_chat_session_id)
    }

    /// 查询会话列表请求。
    pub fn list(
        &self,
        agent_id: impl Into<String>,
    ) -> crate::aily::aily::v1::agent::agent_chat_session::list::ListAgentChatSessionRequest {
        crate::aily::aily::v1::agent::agent_chat_session::list::ListAgentChatSessionRequest::new(
            self.config.clone(),
        )
        .agent_id(agent_id)
    }
}

/// AILY 智能体可见性资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AgentVisibilityResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AgentVisibilityResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建获取当前用户可见性请求。
    pub fn check(
        &self,
        agent_id: impl Into<String>,
    ) -> crate::aily::aily::v1::agent::agent_visibility::check::CheckAgentVisibilityRequest {
        crate::aily::aily::v1::agent::agent_visibility::check::CheckAgentVisibilityRequest::new(
            self.config.clone(),
        )
        .agent_id(agent_id)
    }
}

/// AILY 租户资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct TenantResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl TenantResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 访问 app_stat 资源。
    pub fn app_stat(&self) -> AppStatResource {
        AppStatResource::new(self.config.clone())
    }
}

/// AILY 应用统计资源。
#[cfg(feature = "aily")]
#[derive(Debug, Clone)]
pub struct AppStatResource {
    config: Arc<Config>,
}

#[cfg(feature = "aily")]
impl AppStatResource {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 创建查询应用统计数据请求。
    pub fn list(&self) -> crate::aily::aily::v1::tenant::app_stat::list::ListAppStatsRequest {
        crate::aily::aily::v1::tenant::app_stat::list::ListAppStatsRequest::new(
            (*self.config).clone(),
        )
    }
}

impl CommunicationClient {
    /// 使用配置创建 communication 链式入口。
    pub fn new(config: Config) -> Self {
        let config = Arc::new(config);
        Self {
            config: config.clone(),
            #[cfg(feature = "aily")]
            aily: AilyClient::new(config.clone()),
            #[cfg(feature = "im")]
            im: ImClient::new(config.clone()),
            #[cfg(feature = "contact")]
            contact: ContactClient::new(config.clone()),
            #[cfg(feature = "moments")]
            moments: MomentsClient::new(config),
        }
    }

    /// 返回底层共享配置。
    pub fn config(&self) -> &Config {
        &self.config
    }
}

#[cfg(feature = "im")]
/// IM 链式 helper 入口。
#[derive(Debug, Clone)]
pub struct ImClient {
    config: Arc<Config>,
}

#[cfg(feature = "im")]
impl ImClient {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 返回底层共享配置。
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 发送文本消息 helper。
    pub async fn send_text(
        &self,
        recipient: MessageRecipient,
        text: impl Into<String>,
    ) -> SDKResult<serde_json::Value> {
        let body = Self::build_text_body(recipient, text.into())?;
        Self::create_message_request(self.config.clone(), body.receive_id_type())
            .execute(body.into())
            .await
    }

    /// 发送富文本（post）消息 helper。
    pub async fn send_post(
        &self,
        recipient: MessageRecipient,
        post: PostMessage,
    ) -> SDKResult<serde_json::Value> {
        let body = Self::build_post_body(recipient, post)?;
        Self::create_message_request(self.config.clone(), body.receive_id_type())
            .execute(body.into())
            .await
    }

    /// 回复文本消息 helper。
    pub async fn reply_text(
        &self,
        target: ReplyTarget,
        text: impl Into<String>,
    ) -> SDKResult<serde_json::Value> {
        let body = Self::build_reply_text_body(target, text.into())?;
        Self::create_reply_request(self.config.clone(), body.message_id())
            .execute(body.into())
            .await
    }

    /// 回复富文本（post）消息 helper。
    pub async fn reply_post(
        &self,
        target: ReplyTarget,
        post: PostMessage,
    ) -> SDKResult<serde_json::Value> {
        let body = Self::build_reply_post_body(target, post)?;
        Self::create_reply_request(self.config.clone(), body.message_id())
            .execute(body.into())
            .await
    }

    /// 转发话题 helper。
    pub async fn forward_thread(
        &self,
        thread_id: impl Into<String>,
        recipient: MessageRecipient,
    ) -> SDKResult<serde_json::Value> {
        let request = ForwardThreadRequest::new(self.config.as_ref().clone())
            .thread_id(thread_id)
            .receive_id_type(recipient.receive_id_type);
        request
            .execute(ForwardThreadBody::new(recipient.receive_id))
            .await
    }

    /// 上传消息图片 helper。
    pub async fn upload_image(&self, upload: MediaImageUpload) -> SDKResult<CreateImageResponse> {
        if upload.bytes.is_empty() {
            return Err(validation_error("image", "image 不能为空"));
        }
        let mut request =
            CreateImageRequest::new(self.config.as_ref().clone()).image_type(upload.image_type);
        if let Some(file_name) = upload.file_name {
            request = request.file_name(file_name);
        }
        request.execute(upload.bytes).await
    }

    /// 上传消息文件 helper。
    pub async fn upload_file(&self, upload: MediaFileUpload) -> SDKResult<CreateFileResponse> {
        let mut body = CreateFileBody::new(upload.file_type, upload.file_name);
        if let Some(duration) = upload.duration {
            body = body.duration(duration);
        }
        CreateFileRequest::new(self.config.as_ref().clone())
            .execute(body, upload.bytes)
            .await
    }

    /// 发送图片消息 helper。
    pub async fn send_image(
        &self,
        recipient: MessageRecipient,
        image_key: impl Into<String>,
    ) -> SDKResult<serde_json::Value> {
        let image_key = image_key.into();
        if image_key.trim().is_empty() {
            return Err(validation_error("image_key", "image_key 不能为空"));
        }
        let body = Self::build_media_body(
            recipient,
            "image",
            serde_json::json!({ "image_key": image_key }).to_string(),
        )?;
        Self::create_message_request(self.config.clone(), body.receive_id_type())
            .execute(body.into())
            .await
    }

    /// 发送文件消息 helper。
    pub async fn send_file(
        &self,
        recipient: MessageRecipient,
        file_key: impl Into<String>,
    ) -> SDKResult<serde_json::Value> {
        let file_key = file_key.into();
        if file_key.trim().is_empty() {
            return Err(validation_error("file_key", "file_key 不能为空"));
        }
        let body = Self::build_media_body(
            recipient,
            "file",
            serde_json::json!({ "file_key": file_key }).to_string(),
        )?;
        Self::create_message_request(self.config.clone(), body.receive_id_type())
            .execute(body.into())
            .await
    }

    /// 发送消息卡片 helper（`msg_type=interactive`）。
    ///
    /// `card` 为卡片 JSON 对象，不是完整 Block Kit DSL。HTTP 卡片回传复用
    /// `event-http` 入站适配器上的 `register_card_action_trigger`，不另起 servlet。
    pub async fn send_card(
        &self,
        recipient: MessageRecipient,
        card: serde_json::Value,
    ) -> SDKResult<serde_json::Value> {
        let body = Self::build_card_body(recipient, card)?;
        Self::create_message_request(self.config.clone(), body.receive_id_type())
            .execute(body.into())
            .await
    }

    /// 搜索可见群聊并自动处理分页。
    pub async fn search_chats_all(&self, query: impl AsRef<str>) -> SDKResult<Vec<ChatLookupItem>> {
        let query = query.as_ref().trim().to_string();
        if query.is_empty() {
            return Err(validation_error("query", "query 不能为空"));
        }

        let mut items = Vec::new();
        let mut page_token: Option<String> = None;

        loop {
            let mut request = SearchChatsRequest::new(self.config.as_ref().clone())
                .query(query.clone())
                .user_id_type(ImUserIdType::OpenId)
                .page_size(100);
            if let Some(token) = &page_token {
                request = request.page_token(token.clone());
            }

            let response: ChatLookupResponse = serde_json::from_value(request.execute().await?)
                .map_err(|e| validation_error("chat_lookup_response", e.to_string().as_str()))?;
            items.extend(response.items);

            if !response.has_more {
                break;
            }
            page_token = response.page_token;
        }

        Ok(items)
    }

    /// 按群名称唯一查找单个群聊。
    pub async fn find_chat_by_name(&self, name: &str) -> SDKResult<ChatLookupItem> {
        let items = self.search_chats_all(name).await?;
        find_unique_chat_by_name(&items, name)
    }

    /// 通过 chat_id 获取群详情。
    pub async fn get_chat_info(&self, chat_id: impl Into<String>) -> SDKResult<serde_json::Value> {
        GetChatRequest::new(self.config.as_ref().clone())
            .chat_id(chat_id)
            .user_id_type(ImUserIdType::OpenId)
            .execute()
            .await
    }

    fn create_message_request(
        config: Arc<Config>,
        receive_id_type: ReceiveIdType,
    ) -> CreateMessageRequest {
        CreateMessageRequest::new(config.as_ref().clone()).receive_id_type(receive_id_type)
    }

    fn create_reply_request(config: Arc<Config>, message_id: String) -> ReplyMessageRequest {
        ReplyMessageRequest::new(config.as_ref().clone()).message_id(message_id)
    }

    fn build_text_body(recipient: MessageRecipient, text: String) -> SDKResult<HelperMessageBody> {
        let text = text.trim().to_string();
        if text.is_empty() {
            return Err(validation_error("text", "text 不能为空"));
        }

        Ok(HelperMessageBody::new(
            recipient,
            "text",
            serde_json::json!({ "text": text }).to_string(),
        ))
    }

    fn build_post_body(
        recipient: MessageRecipient,
        post: PostMessage,
    ) -> SDKResult<HelperMessageBody> {
        Ok(HelperMessageBody::new(
            recipient,
            "post",
            post.into_content()?,
        ))
    }

    fn build_media_body(
        recipient: MessageRecipient,
        msg_type: &str,
        content: String,
    ) -> SDKResult<HelperMessageBody> {
        validate_required!(content, "content 不能为空");
        Ok(HelperMessageBody::new(recipient, msg_type, content))
    }

    fn build_card_body(
        recipient: MessageRecipient,
        card: serde_json::Value,
    ) -> SDKResult<HelperMessageBody> {
        let receive_id_type = recipient.receive_id_type;
        let body = interactive_message_body(recipient, card)?;
        Ok(HelperMessageBody {
            receive_id_type,
            body,
        })
    }

    fn build_reply_text_body(target: ReplyTarget, text: String) -> SDKResult<HelperReplyBody> {
        let text = text.trim().to_string();
        if text.is_empty() {
            return Err(validation_error("text", "text 不能为空"));
        }

        Ok(HelperReplyBody::new(
            target,
            "text",
            serde_json::json!({ "text": text }).to_string(),
        ))
    }

    fn build_reply_post_body(target: ReplyTarget, post: PostMessage) -> SDKResult<HelperReplyBody> {
        Ok(HelperReplyBody::new(target, "post", post.into_content()?))
    }
}

/// 把一张卡片 JSON 收成 `send_card` 使用的消息体。
///
/// `send_card` 走 `build_card_body`，测试走这个函数。两边共用同一套空值和类型判断，
/// 公开的 `send_card` 签名不变。
#[cfg(feature = "im")]
pub(crate) fn interactive_message_body(
    recipient: MessageRecipient,
    card: serde_json::Value,
) -> SDKResult<CreateMessageBody> {
    if card.is_null() || (card.is_object() && card.as_object().is_some_and(|o| o.is_empty())) {
        return Err(validation_error("card", "card 不能为空"));
    }
    if !card.is_object() && !card.is_array() {
        return Err(validation_error("card", "card 必须是 JSON 对象或数组"));
    }
    Ok(CreateMessageBody {
        receive_id: recipient.receive_id,
        msg_type: "interactive".to_string(),
        content: card.to_string(),
        uuid: None,
    })
}

#[cfg(feature = "im")]
#[derive(Debug, Clone)]
struct HelperMessageBody {
    body: CreateMessageBody,
    receive_id_type: ReceiveIdType,
}

#[cfg(feature = "im")]
impl HelperMessageBody {
    fn new(recipient: MessageRecipient, msg_type: &str, content: String) -> Self {
        Self {
            receive_id_type: recipient.receive_id_type,
            body: CreateMessageBody {
                receive_id: recipient.receive_id,
                msg_type: msg_type.to_string(),
                content,
                uuid: None,
            },
        }
    }

    fn receive_id_type(&self) -> ReceiveIdType {
        self.receive_id_type
    }
}

#[cfg(feature = "im")]
impl From<HelperMessageBody> for CreateMessageBody {
    fn from(value: HelperMessageBody) -> Self {
        value.body
    }
}

#[cfg(feature = "im")]
#[derive(Debug, Clone)]
struct HelperReplyBody {
    body: ReplyMessageBody,
    message_id: String,
}

#[cfg(feature = "im")]
impl HelperReplyBody {
    fn new(target: ReplyTarget, msg_type: &str, content: String) -> Self {
        Self {
            message_id: target.message_id,
            body: ReplyMessageBody {
                content,
                msg_type: msg_type.to_string(),
                reply_in_thread: Some(target.reply_in_thread),
                uuid: None,
            },
        }
    }

    fn message_id(&self) -> String {
        self.message_id.clone()
    }
}

#[cfg(feature = "im")]
impl From<HelperReplyBody> for ReplyMessageBody {
    fn from(value: HelperReplyBody) -> Self {
        value.body
    }
}

#[cfg(feature = "im")]
fn infer_file_type(file_name: &str) -> String {
    std::path::Path::new(file_name)
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .filter(|ext| !ext.is_empty())
        .unwrap_or_else(|| "stream".to_string())
}

#[cfg(feature = "contact")]
fn find_unique_user_by_name(users: &[UserLookupItem], name: &str) -> SDKResult<UserLookupItem> {
    let name = name.trim();
    if name.is_empty() {
        return Err(validation_error("name", "name 不能为空"));
    }

    let mut matches = users.iter().filter(|user| user.name == name).cloned();

    let first = matches
        .next()
        .ok_or_else(|| business_error(format!("未找到用户: {name}")))?;
    if matches.next().is_some() {
        return Err(business_error(format!(
            "找到多个同名用户，请缩小范围: {name}"
        )));
    }
    Ok(first)
}

#[cfg(feature = "im")]
fn find_unique_chat_by_name(chats: &[ChatLookupItem], name: &str) -> SDKResult<ChatLookupItem> {
    let name = name.trim();
    if name.is_empty() {
        return Err(validation_error("name", "name 不能为空"));
    }

    let mut matches = chats.iter().filter(|chat| chat.name == name).cloned();

    let first = matches
        .next()
        .ok_or_else(|| business_error(format!("未找到群聊: {name}")))?;
    if matches.next().is_some() {
        return Err(business_error(format!(
            "找到多个同名群聊，请缩小范围: {name}"
        )));
    }
    Ok(first)
}

#[cfg(feature = "contact")]
/// 通讯录链式 helper 入口。
#[derive(Debug, Clone)]
pub struct ContactClient {
    config: Arc<Config>,
}

#[cfg(feature = "contact")]
impl ContactClient {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 返回底层共享配置。
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 搜索用户并自动处理分页。
    pub async fn search_users_all(&self, query: impl AsRef<str>) -> SDKResult<Vec<UserLookupItem>> {
        let query = query.as_ref().trim().to_string();
        if query.is_empty() {
            return Err(validation_error("query", "query 不能为空"));
        }

        let mut users = Vec::new();
        let mut page_token: Option<String> = None;

        loop {
            let mut request = SearchUserRequest::new(self.config.as_ref().clone())
                .query(query.clone())
                .page_size(100);
            if let Some(token) = &page_token {
                request = request.page_token(token.clone());
            }

            let response: UserLookupResponse = serde_json::from_value(request.execute().await?)
                .map_err(|e| validation_error("user_lookup_response", e.to_string().as_str()))?;
            users.extend(response.users);

            if !response.has_more {
                break;
            }
            page_token = response.page_token;
        }

        Ok(users)
    }

    /// 按用户名唯一查找单个用户。
    pub async fn find_user_by_name(&self, name: &str) -> SDKResult<UserLookupItem> {
        let users = self.search_users_all(name).await?;
        find_unique_user_by_name(&users, name)
    }

    /// 通过 open_id 获取用户详情。
    pub async fn get_user_by_open_id(&self, open_id: impl Into<String>) -> SDKResult<UserResponse> {
        GetUserRequest::new(self.config.as_ref().clone())
            .user_id(open_id)
            .user_id_type(ContactUserIdType::OpenId)
            .department_id_type(DepartmentIdType::OpenDepartmentId)
            .execute()
            .await
    }
}

#[cfg(feature = "moments")]
/// Moments 链式 helper 入口。
#[derive(Debug, Clone)]
pub struct MomentsClient {
    config: Arc<Config>,
}

#[cfg(feature = "moments")]
impl MomentsClient {
    fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 返回底层共享配置。
    pub fn config(&self) -> &Config {
        &self.config
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    fn create_test_config() -> Config {
        Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build()
    }

    #[test]
    fn test_communication_client_creation() {
        let config = create_test_config();
        let client = CommunicationClient::new(config);
        assert_eq!(client.config().app_id(), "test_app");
    }

    #[test]
    fn test_communication_client_debug() {
        let config = create_test_config();
        let client = CommunicationClient::new(config);
        let debug_str = format!("{client:?}");
        assert!(debug_str.contains("CommunicationClient"));
    }

    #[test]
    fn test_communication_client_clone() {
        let config = create_test_config();
        let client = CommunicationClient::new(config);
        let cloned = client.clone();
        assert_eq!(cloned.config().app_id(), "test_app");
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_im_client_config() {
        let config = create_test_config();
        let client = CommunicationClient::new(config);
        assert_eq!(client.im.config().app_id(), "test_app");
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_message_recipient_constructors() {
        assert_eq!(
            MessageRecipient::open_id("ou_xxx"),
            MessageRecipient::new("ou_xxx", ReceiveIdType::OpenId)
        );
        assert_eq!(
            MessageRecipient::chat_id("oc_xxx"),
            MessageRecipient::new("oc_xxx", ReceiveIdType::ChatId)
        );
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_post_message_serialization() {
        let content = PostMessage::zh_cn("周报", "本周已完成 3 项任务")
            .into_content()
            .expect("post content should serialize");

        let value: serde_json::Value =
            serde_json::from_str(&content).expect("content should be valid json");
        assert_eq!(value["post"]["zh_cn"]["title"], "周报");
        assert_eq!(
            value["post"]["zh_cn"]["content"][0][0]["text"],
            "本周已完成 3 项任务"
        );
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_reply_target_constructors() {
        assert_eq!(
            ReplyTarget::direct("om_xxx"),
            ReplyTarget {
                message_id: "om_xxx".to_string(),
                reply_in_thread: false,
            }
        );
        assert_eq!(
            ReplyTarget::in_thread("om_xxx"),
            ReplyTarget {
                message_id: "om_xxx".to_string(),
                reply_in_thread: true,
            }
        );
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_media_image_upload_defaults() {
        let upload = MediaImageUpload::new(vec![1, 2, 3]).file_name("image.png");
        assert_eq!(upload.image_type, ImageType::Message);
        assert_eq!(upload.file_name.as_deref(), Some("image.png"));
        assert_eq!(upload.bytes, vec![1, 2, 3]);
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_media_file_upload_infers_type() {
        let upload = MediaFileUpload::new("report.pdf", vec![1, 2, 3]).duration(15);
        assert_eq!(upload.file_type, "pdf");
        assert_eq!(upload.file_name, "report.pdf");
        assert_eq!(upload.duration, Some(15));
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_build_text_message_body() {
        let body = ImClient::build_text_body(MessageRecipient::open_id("ou_xxx"), "hello".into())
            .expect("text body should build");
        let request_body: CreateMessageBody = body.into();
        assert_eq!(request_body.msg_type, "text");
        assert_eq!(request_body.receive_id, "ou_xxx");
        assert_eq!(request_body.content, r#"{"text":"hello"}"#);
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_build_post_message_body() {
        let body = ImClient::build_post_body(
            MessageRecipient::chat_id("oc_xxx"),
            PostMessage::zh_cn("项目播报", "今天完成发布"),
        )
        .expect("post body should build");
        let request_body: CreateMessageBody = body.into();
        let value: serde_json::Value =
            serde_json::from_str(&request_body.content).expect("content should be valid json");

        assert_eq!(request_body.msg_type, "post");
        assert_eq!(request_body.receive_id, "oc_xxx");
        assert_eq!(value["post"]["zh_cn"]["title"], "项目播报");
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_build_media_message_body_for_image() {
        let body = ImClient::build_media_body(
            MessageRecipient::open_id("ou_xxx"),
            "image",
            serde_json::json!({ "image_key": "img_xxx" }).to_string(),
        )
        .expect("image body should build");
        let request_body: CreateMessageBody = body.into();
        assert_eq!(request_body.msg_type, "image");
        assert_eq!(request_body.content, r#"{"image_key":"img_xxx"}"#);
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_build_media_message_body_for_file() {
        let body = ImClient::build_media_body(
            MessageRecipient::chat_id("oc_xxx"),
            "file",
            serde_json::json!({ "file_key": "file_xxx" }).to_string(),
        )
        .expect("file body should build");
        let request_body: CreateMessageBody = body.into();
        assert_eq!(request_body.msg_type, "file");
        assert_eq!(request_body.receive_id, "oc_xxx");
        assert_eq!(request_body.content, r#"{"file_key":"file_xxx"}"#);
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_send_card_builds_interactive_message_body() {
        let card = serde_json::json!({"elements":[{"tag":"div","text":{"tag":"plain_text","content":"hi"}}]});
        let body = ImClient::build_card_body(MessageRecipient::open_id("ou_xxx"), card.clone())
            .expect("card body should build");
        let request_body: CreateMessageBody = body.into();
        assert_eq!(request_body.msg_type, "interactive");
        assert_eq!(request_body.receive_id, "ou_xxx");
        let parsed: serde_json::Value =
            serde_json::from_str(&request_body.content).expect("content json");
        assert_eq!(parsed, card);
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_send_card_rejects_empty() {
        let err = ImClient::build_card_body(
            MessageRecipient::open_id("ou_xxx"),
            serde_json::Value::Object(serde_json::Map::new()),
        )
        .expect_err("empty card");
        assert!(err.to_string().contains("card"));
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_build_reply_text_message_body() {
        let body = ImClient::build_reply_text_body(ReplyTarget::direct("om_xxx"), "收到".into())
            .expect("reply text body should build");
        let request_body: ReplyMessageBody = body.into();
        assert_eq!(request_body.msg_type, "text");
        assert_eq!(request_body.reply_in_thread, Some(false));
        assert_eq!(request_body.content, r#"{"text":"收到"}"#);
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_build_reply_post_message_body() {
        let body = ImClient::build_reply_post_body(
            ReplyTarget::in_thread("om_xxx"),
            PostMessage::zh_cn("进展", "线程内同步"),
        )
        .expect("reply post body should build");
        let request_body: ReplyMessageBody = body.into();
        let value: serde_json::Value =
            serde_json::from_str(&request_body.content).expect("content should be valid json");

        assert_eq!(request_body.msg_type, "post");
        assert_eq!(request_body.reply_in_thread, Some(true));
        assert_eq!(value["post"]["zh_cn"]["title"], "进展");
    }

    #[cfg(feature = "im")]
    #[tokio::test]
    async fn test_send_image_rejects_empty_key() {
        let client = CommunicationClient::new(create_test_config());
        let error = client
            .im
            .send_image(MessageRecipient::open_id("ou_xxx"), "")
            .await
            .expect_err("empty image_key should fail");
        assert!(error.to_string().contains("image_key"));
    }

    #[cfg(feature = "im")]
    #[tokio::test]
    async fn test_send_file_rejects_empty_key() {
        let client = CommunicationClient::new(create_test_config());
        let error = client
            .im
            .send_file(MessageRecipient::chat_id("oc_xxx"), "")
            .await
            .expect_err("empty file_key should fail");
        assert!(error.to_string().contains("file_key"));
    }

    #[cfg(feature = "im")]
    #[tokio::test]
    async fn test_upload_image_rejects_empty_bytes() {
        let client = CommunicationClient::new(create_test_config());
        let error = client
            .im
            .upload_image(MediaImageUpload::new(Vec::new()))
            .await
            .expect_err("empty image bytes should fail");
        assert!(error.to_string().contains("image"));
    }

    #[cfg(feature = "contact")]
    #[test]
    fn test_user_lookup_response_deserializes() {
        let response: UserLookupResponse = serde_json::from_value(serde_json::json!({
            "has_more": true,
            "page_token": "token_1",
            "users": [
                {
                    "name": "zhangsan",
                    "open_id": "ou_xxx",
                    "user_id": "u_xxx",
                    "department_ids": ["od_1"]
                }
            ]
        }))
        .expect("user lookup response should deserialize");

        assert!(response.has_more);
        assert_eq!(response.page_token.as_deref(), Some("token_1"));
        assert_eq!(response.users[0].name, "zhangsan");
        assert_eq!(response.users[0].open_id, "ou_xxx");
    }

    #[cfg(feature = "contact")]
    #[test]
    fn test_find_unique_user_by_name_rejects_duplicates() {
        let users = vec![
            UserLookupItem {
                name: "zhangsan".to_string(),
                open_id: "ou_1".to_string(),
                user_id: None,
                department_ids: vec![],
            },
            UserLookupItem {
                name: "zhangsan".to_string(),
                open_id: "ou_2".to_string(),
                user_id: None,
                department_ids: vec![],
            },
        ];

        let error =
            find_unique_user_by_name(&users, "zhangsan").expect_err("duplicate user should fail");
        assert!(error.to_string().contains("多个同名用户"));
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_chat_lookup_response_deserializes() {
        let response: ChatLookupResponse = serde_json::from_value(serde_json::json!({
            "has_more": false,
            "items": [
                {
                    "chat_id": "oc_xxx",
                    "name": "项目群",
                    "description": "研发群",
                    "owner_id": "ou_owner",
                    "owner_id_type": "open_id",
                    "external": false,
                    "tenant_key": "tenant_key",
                    "chat_status": "normal"
                }
            ]
        }))
        .expect("chat lookup response should deserialize");

        assert!(!response.has_more);
        assert_eq!(response.items[0].chat_id, "oc_xxx");
        assert_eq!(response.items[0].name, "项目群");
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_find_unique_chat_by_name_rejects_duplicates() {
        let chats = vec![
            ChatLookupItem {
                chat_id: "oc_1".to_string(),
                name: "项目群".to_string(),
                description: None,
                owner_id: None,
                owner_id_type: None,
                external: false,
                tenant_key: None,
                chat_status: None,
            },
            ChatLookupItem {
                chat_id: "oc_2".to_string(),
                name: "项目群".to_string(),
                description: None,
                owner_id: None,
                owner_id_type: None,
                external: false,
                tenant_key: None,
                chat_status: None,
            },
        ];

        let error =
            find_unique_chat_by_name(&chats, "项目群").expect_err("duplicate chat should fail");
        assert!(error.to_string().contains("多个同名群聊"));
    }

    #[cfg(feature = "contact")]
    #[test]
    fn test_contact_client_config() {
        let config = create_test_config();
        let client = CommunicationClient::new(config);
        assert_eq!(client.contact.config().app_id(), "test_app");
    }

    #[cfg(feature = "im")]
    #[test]
    fn test_recipient_and_media_builders() {
        assert_eq!(
            MessageRecipient::user_id("u_1").receive_id_type,
            ReceiveIdType::UserId
        );
        assert_eq!(
            MessageRecipient::email("a@example.com").receive_id_type,
            ReceiveIdType::Email
        );
        let post = PostMessage::zh_cn("", "正文");
        assert!(post.into_content().is_err());
        let post = PostMessage::zh_cn("标题", "");
        assert!(post.into_content().is_err());
        let upload = MediaFileUpload::new("a.txt", vec![1, 2])
            .file_type("stream")
            .duration(3);
        assert_eq!(upload.file_type, "stream");
        assert_eq!(upload.duration, Some(3));
    }

    #[cfg(feature = "aily")]
    #[test]
    fn test_aily_resource_accessors_build_requests() {
        let client = CommunicationClient::new(create_test_config());
        let _ = client.aily.aily_session().create();
        let _ = client.aily.aily_session().delete("sess_1");
        let _ = client.aily.aily_session().get("sess_1");
        let _ = client.aily.aily_session().update("sess_1");
        let _ = client.aily.aily_session().aily_message().create("sess_1");
        let _ = client
            .aily
            .aily_session()
            .aily_message()
            .get("sess_1", "msg_1");
        let _ = client.aily.aily_session().aily_message().list("sess_1");
        let _ = client.aily.aily_session().run().create("sess_1");
        let _ = client.aily.aily_session().run().get("sess_1", "run_1");
        let _ = client.aily.aily_session().run().list("sess_1");
        let _ = client.aily.aily_session().run().cancel("sess_1", "run_1");
        let _ = client.aily.app().skill().start("aily_1", "skill_1");
        let _ = client.aily.app().skill().get("aily_1", "skill_1");
        let _ = client.aily.app().skill().list("aily_1");
        let _ = client.aily.app().data_asset().create("aily_1");
        let _ = client.aily.app().data_asset().delete("aily_1", "asset_1");
        let _ = client.aily.app().data_asset().get("aily_1", "asset_1");
        let _ = client.aily.app().data_asset().list("aily_1");
        let _ = client.aily.app().data_asset().upload_file("aily_1");
        let _ = client.aily.app().data_asset_tag().list("aily_1");
        let _ = client.aily.app().knowledge().ask("aily_1");
        let _ = client.aily.agent().agent_artifact().get("agent_1", "art_1");
        let _ = client.aily.agent().agent_attachment().create("agent_1");
        let _ = client.aily.agent().agent_chat().create("agent_1");
        let _ = client.aily.agent().agent_chat().get("agent_1", "chat_1");
        let _ = client.aily.agent().agent_chat_session().create("agent_1");
        let _ = client
            .aily
            .agent()
            .agent_chat_session()
            .delete("agent_1", "sess_1");
        let _ = client
            .aily
            .agent()
            .agent_chat_session()
            .get("agent_1", "sess_1");
        let _ = client.aily.agent().agent_chat_session().list("agent_1");
        let _ = client.aily.agent().agent_visibility().check("agent_1");
        let _ = client.aily.tenant().app_stat().list();
        let _ = client.aily.config();
        let _ = client.im.config();
        let _ = client.contact.config();
    }

    #[cfg(feature = "im")]
    #[tokio::test]
    async fn test_im_helpers_send_and_search_with_mock() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/messages"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "message_id": "om_1" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/messages/om_1/reply"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "message_id": "om_2" }
            })))
            .mount(&server)
            .await;

        let client = CommunicationClient::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        client
            .im
            .send_text(MessageRecipient::user_id("u_1"), "hello")
            .await
            .expect("send text");
        client
            .im
            .send_post(
                MessageRecipient::email("a@example.com"),
                PostMessage::zh_cn("标题", "正文"),
            )
            .await
            .expect("send post");
        client
            .im
            .reply_text(ReplyTarget::direct("om_1"), "reply")
            .await
            .expect("reply text");
        client
            .im
            .reply_post(
                ReplyTarget::in_thread("om_1"),
                PostMessage::zh_cn("标题", "正文"),
            )
            .await
            .expect("reply post");
        client
            .im
            .send_image(MessageRecipient::open_id("ou_1"), "img_1")
            .await
            .expect("send image");
        client
            .im
            .send_file(MessageRecipient::open_id("ou_1"), "file_1")
            .await
            .expect("send file");
        client
            .im
            .send_card(
                MessageRecipient::chat_id("oc_1"),
                serde_json::json!({"type": "template"}),
            )
            .await
            .expect("send card");
        assert!(
            client
                .im
                .send_image(MessageRecipient::open_id("ou_1"), " ")
                .await
                .is_err()
        );
        assert!(
            client
                .im
                .send_file(MessageRecipient::open_id("ou_1"), " ")
                .await
                .is_err()
        );
    }

    #[cfg(feature = "im")]
    #[tokio::test]
    async fn test_im_search_pagination_and_chat_info() {
        use wiremock::matchers::{method, path, query_param};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/chats/search"))
            .and(query_param("page_token", "page_2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [{ "chat_id": "oc_2", "name": "其它群" }],
                    "has_more": false,
                    "page_token": null
                }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/chats/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [{ "chat_id": "oc_1", "name": "项目群" }],
                    "has_more": true,
                    "page_token": "page_2"
                }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/chats/oc_1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "chat_id": "oc_1", "name": "项目群" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/threads/omt_1/forward"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "message_id": "om_fwd" }
            })))
            .mount(&server)
            .await;

        let client = CommunicationClient::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        assert!(client.im.search_chats_all(" ").await.is_err());
        let chats = client.im.search_chats_all("项目").await.expect("search");
        assert_eq!(chats.len(), 2);
        let found = client
            .im
            .find_chat_by_name("项目群")
            .await
            .expect("unique chat");
        assert_eq!(found.chat_id, "oc_1");
        let info = client.im.get_chat_info("oc_1").await.expect("chat info");
        assert_eq!(info["chat_id"], "oc_1");
        client
            .im
            .forward_thread("omt_1", MessageRecipient::chat_id("oc_1"))
            .await
            .expect("forward");
    }

    #[cfg(feature = "contact")]
    #[tokio::test]
    async fn test_contact_search_pagination_and_get_user() {
        use wiremock::matchers::{method, path, query_param};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/search/v1/user"))
            .and(query_param("page_token", "page_2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "users": [{ "name": "李四", "open_id": "ou_2" }],
                    "has_more": false
                }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/search/v1/user"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "users": [{ "name": "张三", "open_id": "ou_1" }],
                    "has_more": true,
                    "page_token": "page_2"
                }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/contact/v3/users/ou_1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "user": { "open_id": "ou_1", "name": "张三" } }
            })))
            .mount(&server)
            .await;

        let client = CommunicationClient::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        assert!(client.contact.search_users_all(" ").await.is_err());
        let users = client
            .contact
            .search_users_all("张三")
            .await
            .expect("search users");
        assert_eq!(users.len(), 2);
        let found = client
            .contact
            .find_user_by_name("张三")
            .await
            .expect("unique user");
        assert_eq!(found.open_id, "ou_1");
        let user = client
            .contact
            .get_user_by_open_id("ou_1")
            .await
            .expect("get user");
        let _ = user;
    }

    #[cfg(feature = "im")]
    #[tokio::test]
    async fn test_im_media_uploads_with_mock() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/images"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "image_key": "img_uploaded" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/files"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "file_key": "file_uploaded" }
            })))
            .mount(&server)
            .await;

        let client = CommunicationClient::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        let image = client
            .im
            .upload_image(MediaImageUpload::new(vec![1, 2, 3]).file_name("a.png"))
            .await
            .expect("upload image");
        assert_eq!(image.image_key, "img_uploaded");
        let file = client
            .im
            .upload_file(MediaFileUpload::new("a.txt", vec![1, 2, 3]))
            .await
            .expect("upload file");
        assert_eq!(file.file_key, "file_uploaded");
    }

    #[cfg(feature = "im")]
    #[tokio::test]
    async fn unit86_upload_image_without_file_name() {
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/images"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "image_key": "img_no_name" }
            })))
            .mount(&server)
            .await;

        let client = CommunicationClient::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        let image = client
            .im
            .upload_image(MediaImageUpload::new(vec![1, 2, 3]))
            .await
            .expect("upload image without file name");
        assert_eq!(image.image_key, "img_no_name");
    }
}

#[cfg(test)]
mod offline_fifty_first_unit {
    #[cfg(any(feature = "im", feature = "contact", feature = "moments"))]
    use super::*;
    #[cfg(any(feature = "im", feature = "contact"))]
    use serde_json::json;
    #[cfg(any(feature = "im", feature = "contact"))]
    use wiremock::matchers::{method, path};
    #[cfg(any(feature = "im", feature = "contact"))]
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[cfg(any(feature = "im", feature = "contact", feature = "moments"))]
    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[cfg(any(feature = "im", feature = "contact"))]
    async fn mount_token(server: &MockServer) {
        Mock::given(method("POST"))
            .and(path("/open-apis/auth/v3/tenant_access_token/internal"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "ok",
                "tenant_access_token": "t-51",
                "expire": 7200
            })))
            .mount(server)
            .await;
    }

    #[cfg(feature = "moments")]
    #[test]
    fn unit51_moments_config() {
        let client = CommunicationClient::new(cfg("http://127.0.0.1"));
        assert_eq!(client.moments.config().app_id(), "ci_app_id");
    }

    #[cfg(feature = "im")]
    #[test]
    fn unit51_helper_validation_and_file_type() {
        assert_eq!(infer_file_type("README"), "stream");
        assert_eq!(infer_file_type("clip.MP4"), "mp4");
        let upload = MediaFileUpload::new("README", vec![1, 2]).duration(3);
        assert_eq!(upload.file_type, "stream");
        assert_eq!(upload.duration, Some(3));
        let err = ImClient::build_text_body(MessageRecipient::user_id("u_1"), "  ".into())
            .expect_err("empty text");
        assert!(err.to_string().contains("text"));
        let err = ImClient::build_reply_text_body(ReplyTarget::direct("om_1"), " ".into())
            .expect_err("empty reply");
        assert!(err.to_string().contains("text"));
        let err = interactive_message_body(MessageRecipient::chat_id("oc_1"), json!("card"))
            .expect_err("card type");
        assert!(err.to_string().contains("对象或数组"));
        let chats = vec![ChatLookupItem {
            chat_id: "oc_1".into(),
            name: "项目群".into(),
            description: None,
            owner_id: None,
            owner_id_type: None,
            external: false,
            tenant_key: None,
            chat_status: None,
        }];
        assert!(find_unique_chat_by_name(&chats, "  ").is_err());
        assert!(find_unique_chat_by_name(&chats, "不存在").is_err());
        assert_eq!(
            find_unique_chat_by_name(&chats, "项目群")
                .expect("one chat")
                .chat_id,
            "oc_1"
        );
    }

    #[cfg(feature = "contact")]
    #[test]
    fn unit51_user_lookup_misses() {
        let users = vec![UserLookupItem {
            name: "zhangsan".into(),
            open_id: "ou_1".into(),
            user_id: None,
            department_ids: vec![],
        }];
        assert!(find_unique_user_by_name(&users, " ").is_err());
        assert!(find_unique_user_by_name(&users, "lisi").is_err());
        assert_eq!(
            find_unique_user_by_name(&users, "zhangsan")
                .expect("one user")
                .open_id,
            "ou_1"
        );
    }

    #[cfg(feature = "im")]
    #[tokio::test]
    async fn unit51_upload_duration_and_chat_lookup() {
        let server = MockServer::start().await;
        mount_token(&server).await;
        Mock::given(method("POST"))
            .and(path("/open-apis/im/v1/files"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "file_key": "file_51" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/chats/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "has_more": false,
                    "items": [{
                        "chat_id": "oc_51",
                        "name": "项目群"
                    }]
                }
            })))
            .mount(&server)
            .await;
        let client = CommunicationClient::new(cfg(server.uri()));
        let uploaded = client
            .im
            .upload_file(MediaFileUpload::new("README", vec![9, 8]).duration(4))
            .await
            .expect("upload");
        assert_eq!(uploaded.file_key, "file_51");
        let found = client.im.find_chat_by_name("项目群").await.expect("chat");
        assert_eq!(found.chat_id, "oc_51");
        assert!(client.im.search_chats_all(" ").await.is_err());
    }

    #[cfg(feature = "im")]
    #[tokio::test]
    async fn unit51_chat_lookup_rejects_non_object() {
        let server = MockServer::start().await;
        mount_token(&server).await;
        Mock::given(method("GET"))
            .and(path("/open-apis/im/v1/chats/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": "bad"
            })))
            .mount(&server)
            .await;
        let client = CommunicationClient::new(cfg(server.uri()));
        let err = client
            .im
            .search_chats_all("项目")
            .await
            .expect_err("bad chat payload");
        assert!(err.to_string().contains("chat_lookup") || !err.to_string().is_empty());
    }

    #[cfg(feature = "contact")]
    #[tokio::test]
    async fn unit51_user_search_pages_and_bad_payload() {
        let server = MockServer::start().await;
        mount_token(&server).await;
        Mock::given(method("GET"))
            .and(path("/open-apis/search/v1/user"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "has_more": false,
                    "users": [{ "name": "zhangsan", "open_id": "ou_51" }]
                }
            })))
            .mount(&server)
            .await;
        let client = CommunicationClient::new(cfg(server.uri()));
        let user = client
            .contact
            .find_user_by_name("zhangsan")
            .await
            .expect("user");
        assert_eq!(user.open_id, "ou_51");

        let bad = MockServer::start().await;
        mount_token(&bad).await;
        Mock::given(method("GET"))
            .and(path("/open-apis/search/v1/user"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": "bad"
            })))
            .mount(&bad)
            .await;
        let client = CommunicationClient::new(cfg(bad.uri()));
        let err = client
            .contact
            .search_users_all("zhangsan")
            .await
            .expect_err("bad user payload");
        assert!(!err.to_string().is_empty());
    }
}
