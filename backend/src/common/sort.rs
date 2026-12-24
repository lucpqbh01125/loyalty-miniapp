#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Asc,
    Desc,
}

impl SortDirection {
    pub fn as_sql(self) -> &'static str {
        match self {
            SortDirection::Asc => "ASC",
            SortDirection::Desc => "DESC",
        }
    }
}

pub fn normalize_sort_direction(raw: Option<&str>, default: SortDirection) -> &'static str {
    match raw.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("asc") => SortDirection::Asc.as_sql(),
        Some("desc") => SortDirection::Desc.as_sql(),
        _ => default.as_sql(),
    }
}
