use super::Locale;

pub const KEYS: &[&str] = &[
    "val.workflow.code_required",
    "val.workflow.name_required",
    "val.workflow.invalid_definition",
    "val.workflow.event_type_required",
    "svc.workflow.not_found",
    "svc.workflow.exec_not_found",
    "svc.workflow.version_not_found",
    "svc.workflow.quota_exceeded",
    "svc.workflow.killed_by_platform",
    "svc.workflow.validation_failed",
    "svc.workflow.ledger_credit_reason",
    "svc.workflow.ledger_debit_reason",
    "svc.workflow.tier_upgraded_reason",
    "ctrl.workflow.created",
    "ctrl.workflow.draft_saved",
    "ctrl.workflow.published",
    "ctrl.workflow.status_updated",
    "ctrl.workflow.rolled_back",
    "ctrl.workflow.retried",
    "ctrl.workflow.cohort_triggered",
    "ctrl.workflow.killed",
    "ctrl.workflow.event_ingested",
];

pub fn lookup(locale: Locale, key: &str) -> Option<&'static str> {
    let val = match (locale, key) {
        (Locale::Vi, "val.workflow.code_required") => "Mã quy trình là bắt buộc",
        (Locale::En, "val.workflow.code_required") => "Workflow code is required",
        (Locale::Vi, "val.workflow.name_required") => "Tên quy trình là bắt buộc",
        (Locale::En, "val.workflow.name_required") => "Workflow name is required",
        (Locale::Vi, "val.workflow.invalid_definition") => "Cấu trúc JSON đồ thị quy trình không hợp lệ",
        (Locale::En, "val.workflow.invalid_definition") => "Invalid workflow graph JSON definition",
        (Locale::Vi, "val.workflow.event_type_required") => "Loại sự kiện kích hoạt là bắt buộc",
        (Locale::En, "val.workflow.event_type_required") => "Trigger event type is required",
        (Locale::Vi, "svc.workflow.not_found") => "Không tìm thấy quy trình tự động",
        (Locale::En, "svc.workflow.not_found") => "Workflow not found",
        (Locale::Vi, "svc.workflow.exec_not_found") => "Không tìm thấy lượt thực thi quy trình",
        (Locale::En, "svc.workflow.exec_not_found") => "Workflow execution not found",
        (Locale::Vi, "svc.workflow.version_not_found") => "Không tìm thấy phiên bản quy trình yêu cầu",
        (Locale::En, "svc.workflow.version_not_found") => "Requested workflow version not found",
        (Locale::Vi, "svc.workflow.quota_exceeded") => {
            "Gói dịch vụ hiện tại chỉ cho phép tối đa {0} quy trình đang bật"
        }
        (Locale::En, "svc.workflow.quota_exceeded") => {
            "Current SaaS plan allows at most {0} active workflows"
        }
        (Locale::Vi, "svc.workflow.killed_by_platform") => {
            "Quy trình này đã bị Quản trị Nền tảng khóa khẩn cấp"
        }
        (Locale::En, "svc.workflow.killed_by_platform") => {
            "This workflow was emergency-stopped by Platform Admin"
        }
        (Locale::Vi, "svc.workflow.validation_failed") => {
            "Quy trình còn {0} lỗi cấu hình cần sửa trước khi xuất bản"
        }
        (Locale::En, "svc.workflow.validation_failed") => {
            "Workflow has {0} validation issues to fix before publishing"
        }
        (Locale::Vi, "svc.workflow.ledger_credit_reason") => "Thưởng tự động từ quy trình {0}",
        (Locale::En, "svc.workflow.ledger_credit_reason") => "Automated reward from workflow {0}",
        (Locale::Vi, "svc.workflow.ledger_debit_reason") => "Điều chỉnh điểm từ quy trình {0}",
        (Locale::En, "svc.workflow.ledger_debit_reason") => "Point adjustment from workflow {0}",
        (Locale::Vi, "svc.workflow.tier_upgraded_reason") => {
            "Nâng hạng tự động lên {0} bởi quy trình {1}"
        }
        (Locale::En, "svc.workflow.tier_upgraded_reason") => {
            "Auto-upgraded tier to {0} by workflow {1}"
        }
        (Locale::Vi, "ctrl.workflow.created") => "Đã tạo quy trình tự động mới",
        (Locale::En, "ctrl.workflow.created") => "Created new automation workflow",
        (Locale::Vi, "ctrl.workflow.draft_saved") => "Đã lưu bản nháp quy trình",
        (Locale::En, "ctrl.workflow.draft_saved") => "Saved workflow draft",
        (Locale::Vi, "ctrl.workflow.published") => "Đã xuất bản quy trình phiên bản v{0}",
        (Locale::En, "ctrl.workflow.published") => "Published workflow version v{0}",
        (Locale::Vi, "ctrl.workflow.status_updated") => "Đã cập nhật trạng thái quy trình",
        (Locale::En, "ctrl.workflow.status_updated") => "Updated workflow status",
        (Locale::Vi, "ctrl.workflow.rolled_back") => "Đã khôi phục quy trình về phiên bản v{0}",
        (Locale::En, "ctrl.workflow.rolled_back") => "Rolled back workflow to version v{0}",
        (Locale::Vi, "ctrl.workflow.retried") => "Đã chạy lại lượt thực thi từ bước lỗi",
        (Locale::En, "ctrl.workflow.retried") => "Retried workflow execution",
        (Locale::Vi, "ctrl.workflow.cohort_triggered") => {
            "Đã quét và chạy quy trình cho {0} hội viên"
        }
        (Locale::En, "ctrl.workflow.cohort_triggered") => {
            "Scanned and triggered workflow for {0} members"
        }
        (Locale::Vi, "ctrl.workflow.killed") => "Đã khóa khẩn cấp quy trình trên toàn nền tảng",
        (Locale::En, "ctrl.workflow.killed") => "Emergency kill-switch applied to workflow",
        (Locale::Vi, "ctrl.workflow.event_ingested") => "Đã tiếp nhận và kích hoạt sự kiện quy trình",
        (Locale::En, "ctrl.workflow.event_ingested") => "Ingested and dispatched workflow event",
        _ => return None,
    };
    Some(val)
}
