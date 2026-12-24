use super::Locale;

pub const KEYS: &[&str] = &[
    "val.webhook.order_id_missing",
    "val.webhook.customer_missing",
    "val.webhook.amount_invalid",
    "val.webhook.json_invalid",
    "svc.webhook.default_pos_customer",
    "svc.webhook.refund_disabled",
    "svc.webhook.refund_reason_auto",
    "ctrl.webhook.processed_earn",
    "ctrl.webhook.processed_refund",
    "ctrl.webhook.replayed",
];

pub fn lookup(locale: Locale, key: &str) -> Option<&'static str> {
    let val = match (locale, key) {
        (Locale::Vi, "val.webhook.order_id_missing") => {
            "Gói tin Webhook POS thiếu mã hóa đơn (Code / order_number / external_order_id)"
        }
        (Locale::En, "val.webhook.order_id_missing") => {
            "POS webhook payload is missing an order identifier (Code / order_number / external_order_id)"
        }
        (Locale::Vi, "val.webhook.customer_missing") => {
            "Gói tin Webhook POS thiếu số điện thoại hoặc mã hội viên khách hàng"
        }
        (Locale::En, "val.webhook.customer_missing") => {
            "POS webhook payload is missing a customer phone number or member code"
        }
        (Locale::Vi, "val.webhook.amount_invalid") => {
            "Tổng tiền đơn hàng trong gói tin Webhook POS phải lớn hơn 0 VND"
        }
        (Locale::En, "val.webhook.amount_invalid") => {
            "Order amount in POS webhook payload must be greater than 0 VND"
        }
        (Locale::Vi, "val.webhook.json_invalid") => "Nội dung JSON gói tin Webhook không hợp lệ",
        (Locale::En, "val.webhook.json_invalid") => "Invalid JSON webhook payload",
        (Locale::Vi, "svc.webhook.default_pos_customer") => "Khách hàng POS",
        (Locale::En, "svc.webhook.default_pos_customer") => "POS Customer",
        (Locale::Vi, "svc.webhook.refund_disabled") => {
            "Kết nối POS này đang tắt quyền đồng bộ hoàn đơn (sync_refunds = false)"
        }
        (Locale::En, "svc.webhook.refund_disabled") => {
            "Refund synchronization is disabled on this POS connector"
        }
        (Locale::Vi, "svc.webhook.refund_reason_auto") => {
            "Hoàn đơn tự động từ Webhook {0} ({1})"
        }
        (Locale::En, "svc.webhook.refund_reason_auto") => {
            "Automatic refund synced from {0} webhook ({1})"
        }
        (Locale::Vi, "ctrl.webhook.processed_earn") => {
            "Nhận Webhook {0} thành công · Cộng +{1} điểm"
        }
        (Locale::En, "ctrl.webhook.processed_earn") => {
            "Processed {0} webhook · Credited +{1} points"
        }
        (Locale::Vi, "ctrl.webhook.processed_refund") => {
            "Nhận Webhook hoàn đơn {0} thành công · Thu hồi điểm đơn {1}"
        }
        (Locale::En, "ctrl.webhook.processed_refund") => {
            "Processed {0} refund webhook · Reversed points for order {1}"
        }
        (Locale::Vi, "ctrl.webhook.replayed") => {
            "Gói tin Webhook {0} đã xử lý trước đó (Idempotent Replay · Không cộng trùng điểm)"
        }
        (Locale::En, "ctrl.webhook.replayed") => {
            "Webhook {0} was already processed (Idempotent Replay · Duplicate credit prevented)"
        }
        _ => return None,
    };
    Some(val)
}
