/// 创建块
///
/// 在指定块的子块列表中，新创建一批子块，并放置到指定位置。如果操作成功，接口将返回新创建子块的富文本内容。
/// docPath: /document/ukTMukTMukTM/uUDN04SN0QjL1QDN/document-docx/docx-v1/document-block-children/create
/// doc: <https://open.feishu.cn/document/ukTMukTMukTM/uUDN04SN0QjL1QDN/document-docx/docx-v1/document-block-children/create>
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::ccm::docx::models::common_types::DocxBlock;
use crate::common::{api_endpoints::DocxApiV1, api_utils::*};

/// 创建块请求参数
///
/// - `document_id`、`block_id` 用于拼接 URL（不参与序列化）
/// - `document_revision_id` 为查询参数（不参与序列化）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDocumentBlockChildrenParams {
    /// 文档ID
    #[serde(skip_serializing)]
    pub document_id: String,
    /// 父块ID
    #[serde(skip_serializing)]
    pub block_id: String,
    /// 文档版本号（可选）
    #[serde(skip_serializing)]
    pub document_revision_id: Option<i64>,
    /// 插入位置索引（可选，默认插入到末尾）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<i32>,
    /// 新建的子块列表（按文档定义传入）
    pub children: Vec<serde_json::Value>,
}

/// 创建块响应 data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDocumentBlockChildrenResponse {
    /// 新建子块列表。
    #[serde(default)]
    pub children: Vec<DocxBlock>,
    /// 文档版本号（操作后的文档版本）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_revision_id: Option<i32>,
    /// 幂等标记（请求时传入的 client_token 原样回传）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_token: Option<String>,
}

impl ApiResponseTrait for CreateDocumentBlockChildrenResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 创建块请求
///
/// 用于在文档块下插入一批新的子块。
pub struct CreateDocumentBlockChildrenRequest {
    config: Config,
}

impl CreateDocumentBlockChildrenRequest {
    /// 创建新的创建子块请求。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求
    ///
    /// docPath: /document/ukTMukTMukTM/uUDN04SN0QjL1QDN/document-docx/docx-v1/document-block-children/create
    pub async fn execute(
        self,
        params: CreateDocumentBlockChildrenParams,
    ) -> SDKResult<CreateDocumentBlockChildrenResponse> {
        self.execute_with_options(params, RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        params: CreateDocumentBlockChildrenParams,
        option: RequestOption,
    ) -> SDKResult<CreateDocumentBlockChildrenResponse> {
        validate_required!(params.document_id, "文档ID不能为空");
        validate_required!(params.block_id, "父块ID不能为空");
        validate_required!(params.children, "子块列表不能为空");

        let api_endpoint = DocxApiV1::DocumentBlockChildrenCreate(
            params.document_id.clone(),
            params.block_id.clone(),
        );

        let mut api_request: ApiRequest<CreateDocumentBlockChildrenResponse> = api_endpoint
            .to_request()
            .body(serialize_params(&params, "创建块")?);

        if let Some(document_revision_id) = params.document_revision_id {
            api_request =
                api_request.query("document_revision_id", &document_revision_id.to_string());
        }

        Transport::request_typed(api_request, &self.config, Some(option), "创建块").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST .../blocks/{block_id}/children → CreateDocumentBlockChildrenResponse（children）。
    #[tokio::test]
    async fn test_create_document_block_children_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/docx/v1/documents/doc1/blocks/blk1/children",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success",
                "data": { "children": [{ "block_id": "newBlk", "block_type": 2 }] }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let resp = CreateDocumentBlockChildrenRequest::new(config)
            .execute(CreateDocumentBlockChildrenParams {
                document_id: "doc1".into(),
                block_id: "blk1".into(),
                document_revision_id: Some(1),
                index: None,
                children: vec![json!({ "block_id": "newBlk", "block_type": 2 })],
            })
            .await
            .expect("创建子块应成功");
        assert_eq!(resp.children.len(), 1);
        assert_eq!(resp.children[0].block_id, "newBlk");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/docx/v1/documents/doc1/blocks/blk1/children"
        );
    }
}

#[cfg(test)]
mod unit85_children_create_without_revision {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit85_children_create_without_revision() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/docx/v1/documents/doc085/blocks/blk085/children",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "children": [{ "block_id": "new085", "block_type": 2 }] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = CreateDocumentBlockChildrenRequest::new(config)
            .execute(CreateDocumentBlockChildrenParams {
                document_id: "doc085".into(),
                block_id: "blk085".into(),
                document_revision_id: None,
                index: None,
                children: vec![serde_json::json!({ "block_id": "new085", "block_type": 2 })],
            })
            .await
            .expect("children create without revision");
        assert_eq!(resp.children[0].block_id, "new085");
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("document_revision_id="), "{query}");
    }
}
