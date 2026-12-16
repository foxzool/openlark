//! 用户邮箱模块

/// 用户邮箱别名模块。
pub mod alias;
/// 用户邮箱信任发件人模块。
pub mod allow_sender;
/// 用户邮箱拦截发件人模块。
pub mod blocked_sender;
/// event 模块。
pub mod event;
/// 文件夹模块。
pub mod folder;
/// 联系人模块。
pub mod mail_contact;
/// 消息模块。
pub mod message;
/// profile 模块。
pub mod profile;
/// 规则模块。
pub mod rule;
/// 搜索邮件模块。
pub mod search;
/// 信任/拦截发件人共享模型。
pub mod sender_models;

use openlark_core::config::Config;
use std::sync::Arc;

/// UserMailbox：用户邮箱资源
#[derive(Clone)]
pub struct UserMailbox {
    config: Arc<Config>,
    mailbox_id: String,
}

impl UserMailbox {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            mailbox_id: mailbox_id.into(),
        }
    }

    /// 获取别名管理
    pub fn alias(&self) -> alias::Alias {
        alias::Alias::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 获取事件管理
    pub fn event(&self) -> event::Event {
        event::Event::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 获取文件夹管理
    pub fn folder(&self) -> folder::Folder {
        folder::Folder::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 获取邮件联系人管理
    pub fn mail_contact(&self) -> mail_contact::MailContact {
        mail_contact::MailContact::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 获取消息管理
    pub fn message(&self) -> message::Message {
        message::Message::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 获取规则管理
    pub fn rule(&self) -> rule::Rule {
        rule::Rule::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 获取信任发件人管理。
    pub fn allow_sender(&self) -> allow_sender::AllowSender {
        allow_sender::AllowSender::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 获取拦截发件人管理。
    pub fn blocked_sender(&self) -> blocked_sender::BlockedSender {
        blocked_sender::BlockedSender::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 创建获取自动回复请求。
    pub fn get_auto_reply(&self) -> setting::get_auto_reply::GetAutoReplyRequest {
        setting::get_auto_reply::GetAutoReplyRequest::new(
            (*self.config).clone(),
            self.mailbox_id.clone(),
        )
    }

    /// 创建更新自动回复请求。
    pub fn update_auto_reply(&self) -> setting::update_auto_reply::UpdateAutoReplyRequest {
        setting::update_auto_reply::UpdateAutoReplyRequest::new(
            (*self.config).clone(),
            self.mailbox_id.clone(),
        )
    }

    /// 创建获取自动回复图片下载链接请求。
    pub fn download_url_auto_reply_image(
        &self,
    ) -> setting::download_url_auto_reply_image::DownloadUrlAutoReplyImageRequest {
        setting::download_url_auto_reply_image::DownloadUrlAutoReplyImageRequest::new(
            (*self.config).clone(),
            self.mailbox_id.clone(),
        )
    }

    /// 创建获取用户邮箱信息请求。
    pub fn profile(&self) -> profile::GetUserMailboxProfileRequest {
        profile::GetUserMailboxProfileRequest::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 创建搜索邮件请求。
    pub fn search(&self) -> search::SearchMailRequest {
        search::SearchMailRequest::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 创建取消定时发送请求。
    pub fn cancel_scheduled_send(
        &self,
        message_id: impl Into<String>,
    ) -> draft::cancel_scheduled_send::CancelScheduledSendRequest {
        draft::cancel_scheduled_send::CancelScheduledSendRequest::new(
            self.config.clone(),
            self.mailbox_id.clone(),
            message_id,
        )
    }

    /// 创建获取签名列表请求。
    pub fn get_signatures(&self) -> setting::get_signatures::GetSignaturesRequest {
        setting::get_signatures::GetSignaturesRequest::new(
            self.config.clone(),
            self.mailbox_id.clone(),
        )
    }
}
/// accessible_mailboxes 模块。
pub mod accessible_mailboxes;
/// draft 模块。
pub mod draft;
/// label 模块。
pub mod label;
/// setting 模块。
pub mod setting;
/// template 模块。
pub mod template;
/// thread 模块。
pub mod thread;

pub mod delete;

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::config::Config;

    #[test]
    fn user_mailbox_accessors_build_child_resources() {
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        let mailbox = UserMailbox::new(config, "mb_1");
        let _ = mailbox.alias();
        let _ = mailbox.event();
        let _ = mailbox.folder();
        let _ = mailbox.mail_contact();
        let _ = mailbox.message();
        let _ = mailbox.rule();
        let _ = mailbox.allow_sender();
        let _ = mailbox.blocked_sender();
        let _ = mailbox.get_auto_reply();
        let _ = mailbox.update_auto_reply();
        let _ = mailbox.download_url_auto_reply_image();
        let _ = mailbox.profile();
        let _ = mailbox.search();
        let _ = mailbox.cancel_scheduled_send("msg_1");
        let _ = mailbox.get_signatures();
    }
}
