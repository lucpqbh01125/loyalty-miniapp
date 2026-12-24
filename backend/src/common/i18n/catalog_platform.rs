use super::Locale;

pub const KEYS: &[&str] = &[
    "forbidden_platform_admin",
    "platform_open_api_disabled",
    "platform_subscription_expired",
    "val.platform.code_name_min",
    "val.platform.plan_invalid",
    "val.platform.max_stores_positive",
    "val.platform.vendor_invalid",
    "val.platform.connector_code_name_min",
    "val.platform.amount_positive",
    "val.platform.member_ref_required",
    "ctrl.platform.tenant_provisioned",
    "ctrl.platform.governance_updated",
    "ctrl.platform.tenant_activated",
    "ctrl.platform.tenant_suspended",
    "ctrl.platform.api_key_rotated",
    "ctrl.platform.connector_created",
    "ctrl.platform.connector_updated",
    "ctrl.platform.connector_enabled",
    "ctrl.platform.connector_paused",
    "ctrl.platform.sim_order_ok",
    "svc.platform.connector_not_found",
    "svc.platform.connector_paused",
    "svc.platform.tenant_suspended",
    "svc.platform.audit_provisioned",
    "svc.platform.audit_governance",
    "svc.platform.audit_status_active",
    "svc.platform.audit_status_suspended",
    "svc.platform.audit_api_key_rotated",
    "svc.platform.audit_connector_created",
    "svc.platform.audit_connector_updated",
    "svc.platform.audit_connector_toggled",
];

pub fn lookup(locale: Locale, key: &str) -> Option<&'static str> {
    let val = match (locale, key) {
        (Locale::Vi, "forbidden_platform_admin") => {
            "Tính năng này chỉ dành cho Quản trị Nền tảng PrimeraLabs"
        }
        (Locale::En, "forbidden_platform_admin") => {
            "This action is restricted to PrimeraLabs Platform Admin"
        }
        (Locale::Vi, "platform_open_api_disabled") => {
            "Cổng tích hợp Đa POS (Open API) của doanh nghiệp này đang bị tạm khóa bởi Quản trị Nền tảng"
        }
        (Locale::En, "platform_open_api_disabled") => {
            "External Multi-POS Open API access for this tenant is disabled by Platform Admin"
        }
        (Locale::Vi, "platform_subscription_expired") => {
            "Gói thuê bao nền tảng của doanh nghiệp đã hết hạn, vui lòng liên hệ PrimeraLabs để gia hạn"
        }
        (Locale::En, "platform_subscription_expired") => {
            "Tenant platform subscription has expired, please contact PrimeraLabs to renew"
        }
        (Locale::Vi, "val.platform.code_name_min") => {
            "Mã doanh nghiệp và tên thương hiệu phải có ít nhất 2 ký tự"
        }
        (Locale::En, "val.platform.code_name_min") => {
            "Tenant code and brand name must be at least 2 characters"
        }
        (Locale::Vi, "val.platform.plan_invalid") => {
            "Gói SaaS chỉ chấp nhận BASIC, BUSINESS hoặc ENTERPRISE"
        }
        (Locale::En, "val.platform.plan_invalid") => {
            "SaaS plan must be BASIC, BUSINESS, or ENTERPRISE"
        }
        (Locale::Vi, "val.platform.max_stores_positive") => {
            "Hạn mức chi nhánh tùy chỉnh phải lớn hơn 0"
        }
        (Locale::En, "val.platform.max_stores_positive") => {
            "Custom branch quota override must be greater than 0"
        }
        (Locale::Vi, "val.platform.vendor_invalid") => {
            "Nhà cung cấp POS không nằm trong danh sách hỗ trợ"
        }
        (Locale::En, "val.platform.vendor_invalid") => "Unsupported POS vendor identifier",
        (Locale::Vi, "val.platform.connector_code_name_min") => {
            "Mã kết nối và tên hiển thị POS phải có ít nhất 2 ký tự"
        }
        (Locale::En, "val.platform.connector_code_name_min") => {
            "POS connector code and display name must be at least 2 characters"
        }
        (Locale::Vi, "val.platform.amount_positive") => {
            "Giá trị đơn hàng giả lập phải lớn hơn 0 VND"
        }
        (Locale::En, "val.platform.amount_positive") => {
            "Simulated order amount must be greater than 0 VND"
        }
        (Locale::Vi, "val.platform.member_ref_required") => {
            "Vui lòng chọn hội viên hoặc nhập số điện thoại khách hàng"
        }
        (Locale::En, "val.platform.member_ref_required") => {
            "Please select a member or enter a customer phone number"
        }
        (Locale::Vi, "ctrl.platform.tenant_provisioned") => {
            "Đã cấp phát doanh nghiệp {0} trên nền tảng thành công"
        }
        (Locale::En, "ctrl.platform.tenant_provisioned") => {
            "Provisioned tenant {0} on the platform successfully"
        }
        (Locale::Vi, "ctrl.platform.governance_updated") => {
            "Đã cập nhật gói SaaS và cấu hình điều hành cho doanh nghiệp"
        }
        (Locale::En, "ctrl.platform.governance_updated") => {
            "Updated SaaS plan and governance policy for tenant"
        }
        (Locale::Vi, "ctrl.platform.tenant_activated") => {
            "Đã kích hoạt lại hoạt động cho doanh nghiệp {0}"
        }
        (Locale::En, "ctrl.platform.tenant_activated") => {
            "Reactivated tenant {0} successfully"
        }
        (Locale::Vi, "ctrl.platform.tenant_suspended") => {
            "Đã tạm khóa doanh nghiệp {0} trên toàn nền tảng"
        }
        (Locale::En, "ctrl.platform.tenant_suspended") => {
            "Suspended tenant {0} across the platform"
        }
        (Locale::Vi, "ctrl.platform.api_key_rotated") => {
            "Đã cấp lại khóa kết nối Master API Key mới cho doanh nghiệp"
        }
        (Locale::En, "ctrl.platform.api_key_rotated") => {
            "Rotated Master API Key for tenant successfully"
        }
        (Locale::Vi, "ctrl.platform.connector_created") => {
            "Đã thêm kết nối POS mới vào Trung tâm Đa POS"
        }
        (Locale::En, "ctrl.platform.connector_created") => {
            "Added new POS connector to Multi-POS Hub"
        }
        (Locale::Vi, "ctrl.platform.connector_updated") => "Đã cập nhật cấu hình kết nối POS",
        (Locale::En, "ctrl.platform.connector_updated") => "Updated POS connector configuration",
        (Locale::Vi, "ctrl.platform.connector_enabled") => "Đã kích hoạt luồng đồng bộ POS",
        (Locale::En, "ctrl.platform.connector_enabled") => "Enabled POS sync connector",
        (Locale::Vi, "ctrl.platform.connector_paused") => "Đã tạm ngắt luồng đồng bộ POS",
        (Locale::En, "ctrl.platform.connector_paused") => "Paused POS sync connector",
        (Locale::Vi, "ctrl.platform.sim_order_ok") => {
            "Đồng bộ đơn từ {0} thành công (+{1} điểm)"
        }
        (Locale::En, "ctrl.platform.sim_order_ok") => {
            "Synced order from {0} successfully (+{1} points)"
        }
        (Locale::Vi, "svc.platform.connector_not_found") => "Không tìm thấy kết nối POS yêu cầu",
        (Locale::En, "svc.platform.connector_not_found") => "POS connector not found",
        (Locale::Vi, "svc.platform.connector_paused") => {
            "Kết nối POS này đang bị Quản trị Nền tảng tạm ngắt"
        }
        (Locale::En, "svc.platform.connector_paused") => {
            "This POS connector is currently paused by Platform Admin"
        }
        (Locale::Vi, "svc.platform.tenant_suspended") => {
            "Doanh nghiệp này đang bị tạm khóa trên nền tảng"
        }
        (Locale::En, "svc.platform.tenant_suspended") => {
            "This tenant is currently suspended on the platform"
        }
        (Locale::Vi, "svc.platform.audit_provisioned") => {
            "Quản trị Nền tảng khởi tạo doanh nghiệp mới ({0})"
        }
        (Locale::En, "svc.platform.audit_provisioned") => {
            "Platform Admin provisioned new tenant ({0})"
        }
        (Locale::Vi, "svc.platform.audit_governance") => {
            "Cập nhật gói thuê bao {0} và hạn mức điều hành"
        }
        (Locale::En, "svc.platform.audit_governance") => {
            "Updated subscription plan {0} and governance limits"
        }
        (Locale::Vi, "svc.platform.audit_status_active") => {
            "Kích hoạt lại trạng thái hoạt động doanh nghiệp"
        }
        (Locale::En, "svc.platform.audit_status_active") => "Reactivated tenant operational status",
        (Locale::Vi, "svc.platform.audit_status_suspended") => {
            "Tạm khóa doanh nghiệp từ bảng điều khiển nền tảng"
        }
        (Locale::En, "svc.platform.audit_status_suspended") => {
            "Suspended tenant from platform control plane"
        }
        (Locale::Vi, "svc.platform.audit_api_key_rotated") => {
            "Xoay vòng khóa kết nối Master API Key"
        }
        (Locale::En, "svc.platform.audit_api_key_rotated") => "Rotated Master API Key credentials",
        (Locale::Vi, "svc.platform.audit_connector_created") => {
            "Thêm kết nối POS {0} ({1})"
        }
        (Locale::En, "svc.platform.audit_connector_created") => {
            "Created POS connector {0} ({1})"
        }
        (Locale::Vi, "svc.platform.audit_connector_updated") => {
            "Cập nhật kết nối POS {0}"
        }
        (Locale::En, "svc.platform.audit_connector_updated") => "Updated POS connector {0}",
        (Locale::Vi, "svc.platform.audit_connector_toggled") => {
            "Chuyển trạng thái kết nối POS {0} sang {1}"
        }
        (Locale::En, "svc.platform.audit_connector_toggled") => {
            "Switched POS connector {0} status to {1}"
        }
        _ => return None,
    };
    Some(val)
}
