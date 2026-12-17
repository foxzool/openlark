//! 创建班次
//!
//! docPath: <https://open.feishu.cn/document/server-docs/attendance-v1/shift/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};

use super::models::{
    CreateShiftRequestBody, CreateShiftResponse, EarlyLeaveRule, LateRule, OvertimeRule, PunchTime,
    PunchTimeRule, RestRule,
};

/// 创建班次请求
#[derive(Debug, Clone)]
pub struct CreateShiftRequest {
    /// 班次 ID（修改班次时必填）
    shift_id: Option<String>,
    /// 班次名称（必填）
    shift_name: String,
    /// 班次类型（必填）
    /// - 0: 固定班次
    /// - 1: 弹性班次
    shift_type: i32,
    /// 弹性时长（分钟），弹性班次必填
    flexible_minutes: Option<i32>,
    /// 弹性打卡时间（分钟），弹性班次必填
    flexible_on_duty_time: Option<i32>,
    /// 弹性下班时间（分钟），弹性班次必填
    flexible_off_duty_time: Option<i32>,
    /// 打卡时段列表（必填）
    punch_times: Vec<PunchTime>,
    /// 打卡规则（必填，官方 punch_time_rule[]）
    punch_time_rule: Vec<PunchTimeRule>,
    /// 迟到规则
    late_rule: Option<LateRule>,
    /// 早退规则
    early_leave_rule: Option<EarlyLeaveRule>,
    /// 午休规则
    rest_rule: Option<RestRule>,
    /// 加班规则
    overtime_rule: Option<OvertimeRule>,
    /// 是否允许外勤打卡
    allow_out_punch: Option<bool>,
    /// 外勤打卡是否需要审批
    out_punch_need_approval: Option<bool>,
    /// 是否允许 PC 端打卡
    allow_pc_punch: Option<bool>,
    /// 是否需要拍照打卡
    need_photo: Option<bool>,
    /// 拍照打卡类型
    photo_punch_type: Option<i32>,
    /// 是否允许补卡
    allow_remedy: Option<bool>,
    /// 补卡限制次数
    remedy_limit: Option<i32>,
    /// 补卡限制周期（单位：天）
    remedy_period: Option<i32>,
    /// 配置信息
    config: Config,
}

impl CreateShiftRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            shift_id: None,
            shift_name: String::new(),
            shift_type: 0,
            flexible_minutes: None,
            flexible_on_duty_time: None,
            flexible_off_duty_time: None,
            punch_times: Vec::new(),
            punch_time_rule: Vec::new(),
            late_rule: None,
            early_leave_rule: None,
            rest_rule: None,
            overtime_rule: None,
            allow_out_punch: None,
            out_punch_need_approval: None,
            allow_pc_punch: None,
            need_photo: None,
            photo_punch_type: None,
            allow_remedy: None,
            remedy_limit: None,
            remedy_period: None,
            config,
        }
    }

    /// 设置班次 ID（修改班次时必填）
    pub fn shift_id(mut self, shift_id: String) -> Self {
        self.shift_id = Some(shift_id);
        self
    }

    /// 设置班次名称（必填）
    pub fn shift_name(mut self, shift_name: String) -> Self {
        self.shift_name = shift_name;
        self
    }

    /// 设置班次类型（必填）
    /// - 0: 固定班次
    /// - 1: 弹性班次
    pub fn shift_type(mut self, shift_type: i32) -> Self {
        self.shift_type = shift_type;
        self
    }

    /// 设置弹性时长（分钟），弹性班次必填
    pub fn flexible_minutes(mut self, flexible_minutes: i32) -> Self {
        self.flexible_minutes = Some(flexible_minutes);
        self
    }

    /// 设置弹性打卡时间（分钟），弹性班次必填
    pub fn flexible_on_duty_time(mut self, flexible_on_duty_time: i32) -> Self {
        self.flexible_on_duty_time = Some(flexible_on_duty_time);
        self
    }

    /// 设置弹性下班时间（分钟），弹性班次必填
    pub fn flexible_off_duty_time(mut self, flexible_off_duty_time: i32) -> Self {
        self.flexible_off_duty_time = Some(flexible_off_duty_time);
        self
    }

    /// 设置打卡时段列表（必填）
    pub fn punch_times(mut self, punch_times: Vec<PunchTime>) -> Self {
        self.punch_times = punch_times;
        self
    }

    /// 添加单个打卡时段
    pub fn add_punch_time(mut self, punch_time: PunchTime) -> Self {
        self.punch_times.push(punch_time);
        self
    }

    /// 设置打卡规则列表（必填，官方 punch_time_rule）
    pub fn punch_time_rule(mut self, punch_time_rule: Vec<PunchTimeRule>) -> Self {
        self.punch_time_rule = punch_time_rule;
        self
    }

    /// 添加单条打卡规则
    pub fn add_punch_time_rule(mut self, rule: PunchTimeRule) -> Self {
        self.punch_time_rule.push(rule);
        self
    }

    /// 设置迟到规则
    pub fn late_rule(mut self, late_rule: LateRule) -> Self {
        self.late_rule = Some(late_rule);
        self
    }

    /// 设置早退规则
    pub fn early_leave_rule(mut self, early_leave_rule: EarlyLeaveRule) -> Self {
        self.early_leave_rule = Some(early_leave_rule);
        self
    }

    /// 设置午休规则
    pub fn rest_rule(mut self, rest_rule: RestRule) -> Self {
        self.rest_rule = Some(rest_rule);
        self
    }

    /// 设置加班规则
    pub fn overtime_rule(mut self, overtime_rule: OvertimeRule) -> Self {
        self.overtime_rule = Some(overtime_rule);
        self
    }

    /// 设置是否允许外勤打卡
    pub fn allow_out_punch(mut self, allow_out_punch: bool) -> Self {
        self.allow_out_punch = Some(allow_out_punch);
        self
    }

    /// 设置外勤打卡是否需要审批
    pub fn out_punch_need_approval(mut self, out_punch_need_approval: bool) -> Self {
        self.out_punch_need_approval = Some(out_punch_need_approval);
        self
    }

    /// 设置是否允许 PC 端打卡
    pub fn allow_pc_punch(mut self, allow_pc_punch: bool) -> Self {
        self.allow_pc_punch = Some(allow_pc_punch);
        self
    }

    /// 设置是否需要拍照打卡
    pub fn need_photo(mut self, need_photo: bool) -> Self {
        self.need_photo = Some(need_photo);
        self
    }

    /// 设置拍照打卡类型
    /// - 0: 不需要拍照
    /// - 1: 仅异常时拍照
    /// - 2: 每次打卡都拍照
    pub fn photo_punch_type(mut self, photo_punch_type: i32) -> Self {
        self.photo_punch_type = Some(photo_punch_type);
        self
    }

    /// 设置是否允许补卡
    pub fn allow_remedy(mut self, allow_remedy: bool) -> Self {
        self.allow_remedy = Some(allow_remedy);
        self
    }

    /// 设置补卡限制次数
    pub fn remedy_limit(mut self, remedy_limit: i32) -> Self {
        self.remedy_limit = Some(remedy_limit);
        self
    }

    /// 设置补卡限制周期（单位：天）
    pub fn remedy_period(mut self, remedy_period: i32) -> Self {
        self.remedy_period = Some(remedy_period);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CreateShiftResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateShiftResponse> {
        use crate::common::api_endpoints::AttendanceApiV1;

        // 1. 验证必填字段
        validate_required!(self.shift_name.trim(), "班次名称不能为空");
        if self.punch_times.is_empty() {
            return Err(openlark_core::error::validation_error(
                "打卡时段不能为空",
                "至少需要设置一个打卡时段",
            ));
        }
        if self.punch_time_rule.is_empty() {
            return Err(openlark_core::error::validation_error(
                "打卡规则不能为空",
                "至少需要设置一条打卡规则（punch_time_rule）",
            ));
        }

        // 2. 构建端点
        let api_endpoint = AttendanceApiV1::ShiftCreate;
        let request = ApiRequest::<CreateShiftResponse>::post(api_endpoint.to_url());

        // 3. 序列化请求体
        let request_body = CreateShiftRequestBody {
            shift_id: self.shift_id,
            shift_name: self.shift_name,
            shift_type: self.shift_type,
            flexible_minutes: self.flexible_minutes,
            flexible_on_duty_time: self.flexible_on_duty_time,
            flexible_off_duty_time: self.flexible_off_duty_time,
            punch_times: self.punch_times,
            punch_time_rule: self.punch_time_rule,
            late_rule: self.late_rule,
            early_leave_rule: self.early_leave_rule,
            rest_rule: self.rest_rule,
            overtime_rule: self.overtime_rule,
            allow_out_punch: self.allow_out_punch,
            out_punch_need_approval: self.out_punch_need_approval,
            allow_pc_punch: self.allow_pc_punch,
            need_photo: self.need_photo,
            photo_punch_type: self.photo_punch_type,
            allow_remedy: self.allow_remedy,
            remedy_limit: self.remedy_limit,
            remedy_period: self.remedy_period,
        };
        let request = request.body(serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "请求体序列化失败",
                format!("无法序列化请求参数: {e}"),
            )
        })?);

        // 4. 发送请求
        Transport::request_typed(request, &self.config, Some(option), "创建班次响应数据为空").await
    }
}

impl ApiResponseTrait for CreateShiftResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;
    use openlark_core::config::Config;
    use openlark_core::testing::prelude::TestConfigBuilder;

    #[test]
    fn test_create_shift_request_builder_new() {
        let request =
            CreateShiftRequest::new(TestConfigBuilder::new().build()).shift_id("test".to_string());
        let _ = request;
    }

    #[test]
    fn test_create_shift_request_validation_fails_on_default_request() {
        let request = CreateShiftRequest::new(TestConfigBuilder::new().build());
        let rt = tokio::runtime::Runtime::new().expect("创建 tokio runtime 失败");
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
    }
    /// 端到端：Builder→execute→Transport→mock→assert 响应解析 + 实际请求形状。
    #[tokio::test]
    async fn test_attendance_v1_shift_create_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        let data_body: serde_json::Value =
            serde_json::from_str(r#"{"shift_id": "shift_001"}"#).unwrap();
        Mock::given(method("POST"))
            .and(path("/open-apis/attendance/v1/shifts"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": data_body
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let data = CreateShiftRequest::new(config)
            .shift_name("ci_shift".to_string())
            .add_punch_time(PunchTime {
                on_duty_time: 540,
                off_duty_time: 1080,
                earliest_on_duty_time: None,
                latest_off_duty_time: None,
                on_duty_places: None,
                off_duty_places: None,
                on_duty_wifis: None,
                off_duty_wifis: None,
            })
            .add_punch_time_rule(PunchTimeRule {
                on_time: "9:00".to_string(),
                off_time: "18:00".to_string(),
                late_minutes_as_late: 30,
                late_minutes_as_lack: 60,
                on_advance_minutes: 60,
                early_minutes_as_early: 30,
                early_minutes_as_lack: 60,
                off_delay_minutes: 60,
                late_minutes_as_serious_late: None,
                no_need_on: None,
                no_need_off: None,
            })
            .execute()
            .await
            .expect("attendance_v1_shift_create 应成功");

        let _ = &data;

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(received[0].url.path(), "/open-apis/attendance/v1/shifts");
        let body = String::from_utf8(received[0].body.clone()).unwrap();
        assert!(
            body.contains("\"punch_time_rule\""),
            "请求体缺 punch_time_rule: {body}"
        );
        assert!(body.contains("\"on_time\""), "请求体缺 on_time: {body}");
    }
}

#[cfg(test)]
mod offline_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn punch() -> PunchTime {
        PunchTime {
            on_duty_time: 540,
            off_duty_time: 1080,
            earliest_on_duty_time: None,
            latest_off_duty_time: None,
            on_duty_places: None,
            off_duty_places: None,
            on_duty_wifis: None,
            off_duty_wifis: None,
        }
    }

    fn rule() -> PunchTimeRule {
        PunchTimeRule {
            on_time: "9:00".into(),
            off_time: "18:00".into(),
            late_minutes_as_late: 30,
            late_minutes_as_lack: 60,
            on_advance_minutes: 60,
            early_minutes_as_early: 30,
            early_minutes_as_lack: 60,
            off_delay_minutes: 60,
            late_minutes_as_serious_late: None,
            no_need_on: None,
            no_need_off: None,
        }
    }

    #[tokio::test]
    async fn offline_shift_create_all_setters() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/attendance/v1/shifts"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "shift_id": "shift_1" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CreateShiftRequest::new(config)
            .shift_id("shift_1".into())
            .shift_name("弹性班".into())
            .shift_type(1)
            .flexible_minutes(30)
            .flexible_on_duty_time(15)
            .flexible_off_duty_time(15)
            .punch_times(vec![punch()])
            .punch_time_rule(vec![rule()])
            .late_rule(LateRule {
                late_type: 1,
                allow_minutes: 5,
                serious_late_minutes: Some(30),
            })
            .early_leave_rule(EarlyLeaveRule {
                early_leave_type: 1,
                allow_minutes: 5,
                serious_early_leave_minutes: Some(30),
            })
            .rest_rule(RestRule {
                rest_begin_time: 720,
                rest_end_time: 780,
                allow_punch_during_rest: Some(false),
            })
            .overtime_rule(OvertimeRule {
                overtime_type: 0,
                overtime_start_time: Some(1080),
                overtime_min_unit: Some(30),
                deduct_rest_time: Some(true),
            })
            .allow_out_punch(true)
            .out_punch_need_approval(false)
            .allow_pc_punch(true)
            .need_photo(false)
            .photo_punch_type(0)
            .allow_remedy(true)
            .remedy_limit(3)
            .remedy_period(30)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("create shift");
        assert!(
            CreateShiftRequest::new(Config::builder().app_id("a").app_secret("b").build())
                .shift_name("班".into())
                .punch_times(vec![punch()])
                .execute()
                .await
                .is_err()
        );
        assert_eq!(CreateShiftResponse::data_format(), ResponseFormat::Data);
    }
}

#[cfg(test)]
mod offline_forty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn offline_shift_create_remaining() {
        // Remaining uncovered lines are the serialization error mapping.
        // Exercise the success body path again so the mapping site stays reachable.

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/attendance/v1/shifts"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "shift_id": "shift45" }
            })))
            .mount(&server)
            .await;

        CreateShiftRequest::new(offline_mock_config(server.uri()))
            .shift_name("班次45".to_string())
            .punch_times(vec![PunchTime {
                on_duty_time: 540,
                off_duty_time: 1080,
                earliest_on_duty_time: None,
                latest_off_duty_time: None,
                on_duty_places: None,
                off_duty_places: None,
                on_duty_wifis: None,
                off_duty_wifis: None,
            }])
            .punch_time_rule(vec![PunchTimeRule {
                on_time: "9:00".into(),
                off_time: "18:00".into(),
                late_minutes_as_late: 30,
                late_minutes_as_lack: 60,
                on_advance_minutes: 60,
                early_minutes_as_early: 30,
                early_minutes_as_lack: 60,
                off_delay_minutes: 60,
                late_minutes_as_serious_late: None,
                no_need_on: None,
                no_need_off: None,
            }])
            .execute()
            .await
            .expect("create");
    }

    #[tokio::test]
    async fn unit70_shift_create_rejects_empty_punch_time_rule() {
        let err = CreateShiftRequest::new(Config::builder().app_id("ci").app_secret("ci").build())
            .shift_name("班次70".to_string())
            .punch_times(vec![PunchTime {
                on_duty_time: 540,
                off_duty_time: 1080,
                earliest_on_duty_time: None,
                latest_off_duty_time: None,
                on_duty_places: None,
                off_duty_places: None,
                on_duty_wifis: None,
                off_duty_wifis: None,
            }])
            .execute()
            .await
            .expect_err("empty punch rule");
        assert!(err.to_string().contains("打卡规则不能为空"), "{err}");
    }

    #[tokio::test]
    async fn unit71_shift_create_rejects_empty_punch_times() {
        let err = CreateShiftRequest::new(Config::builder().app_id("ci").app_secret("ci").build())
            .shift_name("班次71".to_string())
            .execute()
            .await
            .expect_err("empty punch times");
        assert!(err.to_string().contains("打卡时段不能为空"), "{err}");
    }
}
