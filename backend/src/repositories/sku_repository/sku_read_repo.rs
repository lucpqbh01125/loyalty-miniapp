use sea_orm::{ConnectionTrait, DbBackend, FromQueryResult, Statement};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::prelude::Sku;
use crate::models::sku::{CatalogSkuView, PortalSkuView};
use crate::repositories::base_repository::BaseRepository;

pub async fn list_pos_catalog<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    category: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<CatalogSkuView>, AppError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT s.id, s.sku_code, s.barcode, s.name, s.category, s.description, s.image_url, s.sale_price_vnd, s.cost_price_vnd, s.unit,
               s.bonus_points,
               COALESCE(inv.quantity, 0) AS stock_quantity,
               COALESCE(inv.low_stock_threshold, 10) AS low_stock_threshold,
               (COALESCE(inv.quantity, 0) <= COALESCE(inv.low_stock_threshold, 10)) AS is_low_stock
        FROM skus s
        LEFT JOIN store_inventories inv ON inv.sku_id = s.id AND inv.store_id = $2
        WHERE s.tenant_id = $1 AND s.is_active = TRUE
          AND ($3::text IS NULL OR s.category = $3)
          AND ($4::text IS NULL OR LOWER(s.name) LIKE $4 OR LOWER(s.sku_code) LIKE $4 OR LOWER(s.barcode) LIKE $4 OR LOWER(s.description) LIKE $4)
        ORDER BY s.category ASC, s.name ASC
        "#,
        [
            tenant_id.into(),
            store_id.into(),
            category.map(ToOwned::to_owned).into(),
            search.map(ToOwned::to_owned).into(),
        ],
    );
    Ok(CatalogSkuView::find_by_statement(stmt).all(db).await?)
}

pub async fn list_portal_skus<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    store_id: Uuid,
    category: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<PortalSkuView>, AppError> {
    let stmt = Statement::from_sql_and_values(
        DbBackend::Postgres,
        r#"
        SELECT s.id, s.sku_code, s.barcode, s.name, s.category, s.description, s.image_url, s.sale_price_vnd, s.cost_price_vnd,
               s.unit, s.bonus_points, s.is_active,
               COALESCE(inv.quantity, 0) AS stock_quantity,
               COALESCE(inv.low_stock_threshold, 10) AS low_stock_threshold,
               (COALESCE(inv.quantity, 0) <= COALESCE(inv.low_stock_threshold, 10)) AS is_low_stock,
               COALESCE(chain_tot.total_qty, 0)::bigint AS chain_stock_quantity,
               s.created_at
        FROM skus s
        LEFT JOIN store_inventories inv ON inv.sku_id = s.id AND inv.store_id = $2
        LEFT JOIN (
            SELECT si.sku_id, SUM(si.quantity)::bigint AS total_qty
            FROM store_inventories si
            JOIN stores st ON st.id = si.store_id AND st.is_active = TRUE
            WHERE si.tenant_id = $1
            GROUP BY si.sku_id
        ) chain_tot ON chain_tot.sku_id = s.id
        WHERE s.tenant_id = $1
          AND ($3::text IS NULL OR s.category = $3)
          AND ($4::text IS NULL OR LOWER(s.name) LIKE $4 OR LOWER(s.sku_code) LIKE $4 OR LOWER(s.barcode) LIKE $4 OR LOWER(s.description) LIKE $4)
        ORDER BY s.is_active DESC, s.category ASC, s.name ASC
        "#,
        [
            tenant_id.into(),
            store_id.into(),
            category.map(ToOwned::to_owned).into(),
            search.map(ToOwned::to_owned).into(),
        ],
    );
    Ok(PortalSkuView::find_by_statement(stmt).all(db).await?)
}

pub async fn lock_sku_for_update<C: ConnectionTrait>(
    db: &C,
    sku_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(String, i64, i64, bool)>, AppError> {
    let row = BaseRepository::<Sku>::lock_by_id_scoped(db, tenant_id, sku_id).await?;
    Ok(row.map(|s| (s.sku_code, s.sale_price_vnd, s.cost_price_vnd, s.is_active)))
}

pub async fn find_sku_meta<C: ConnectionTrait>(
    db: &C,
    sku_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(String, String)>, AppError> {
    let row = BaseRepository::<Sku>::find_by_id_scoped(db, tenant_id, sku_id).await?;
    Ok(row.map(|s| (s.sku_code, s.name)))
}
