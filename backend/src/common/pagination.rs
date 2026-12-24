use serde::Deserialize;

use crate::constants::pagination::{DEFAULT_PAGE, DEFAULT_PER_PAGE, MAX_PER_PAGE};

#[derive(Debug, Clone, Copy, Default, Deserialize)]
pub struct PaginationParams {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NormalizedPagination {
    pub page: i64,
    pub per_page: i64,
    pub limit: i64,
    pub offset: i64,
}

impl PaginationParams {
    pub fn normalized(self) -> NormalizedPagination {
        self.normalized_with_default(DEFAULT_PER_PAGE)
    }

    pub fn normalized_with_default(self, default_per_page: i64) -> NormalizedPagination {
        let page = self.page.unwrap_or(DEFAULT_PAGE).max(1);
        let fallback = default_per_page.clamp(1, MAX_PER_PAGE);
        let per_page = self.per_page.unwrap_or(fallback).clamp(1, MAX_PER_PAGE);
        let offset = (page - 1).saturating_mul(per_page);
        NormalizedPagination {
            page,
            per_page,
            limit: per_page,
            offset,
        }
    }
}
