use chrono::{DateTime, Duration, FixedOffset, NaiveDate, TimeZone, Utc};

const VN_OFFSET_SECONDS: i32 = 7 * 3600;

pub fn now_utc() -> DateTime<Utc> {
    Utc::now()
}

pub fn vn_offset() -> FixedOffset {
    FixedOffset::east_opt(VN_OFFSET_SECONDS).expect("UTC+07:00 offset must be valid")
}

pub fn to_vn_date(dt: DateTime<Utc>) -> NaiveDate {
    dt.with_timezone(&vn_offset()).date_naive()
}

pub fn current_vn_date() -> NaiveDate {
    to_vn_date(now_utc())
}

pub fn vn_day_utc_bounds(day: NaiveDate) -> (DateTime<Utc>, DateTime<Utc>) {
    let offset = vn_offset();
    let start_naive = day
        .and_hms_opt(0, 0, 0)
        .expect("Midnight naive datetime must be valid");
    let start_local = offset
        .from_local_datetime(&start_naive)
        .single()
        .expect("Fixed UTC+07:00 offset has no ambiguous times");
    let start_utc = start_local.with_timezone(&Utc);
    let end_utc = start_utc + Duration::days(1);
    (start_utc, end_utc)
}
