//! 离线覆盖错误记录在带 request id 时的映射分支。

use openlark_core::error::{ErrorRecord, validation_error};

#[test]
fn unit73_error_record_keeps_request_id() {
    let err = validation_error("name", "bad").with_request_id("req-73");
    let record = ErrorRecord::from(&err);
    assert_eq!(record.request_id.as_deref(), Some("req-73"));
    assert_eq!(record.message, err.to_string());
}
