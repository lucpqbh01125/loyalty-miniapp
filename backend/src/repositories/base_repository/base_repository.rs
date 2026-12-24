use std::marker::PhantomData;

use sea_orm::sea_query::extension::postgres::PgExpr;
use sea_orm::sea_query::Expr;
use sea_orm::{
    ActiveModelBehavior, ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, EntityTrait,
    IntoActiveModel, PaginatorTrait, PrimaryKeyTrait, QueryFilter, QuerySelect, Select,
};
use uuid::Uuid;

use crate::common::error::AppError;
use crate::models::entities::{
    audit_log, campaign, idempotency_record, loyalty_mission, loyalty_rule, member, member_checkin,
    member_mission_claim, order, point_ledger_entry, pos_bill, pos_connector, pos_shift,
    pos_webhook_log, redemption, reward, sku,
    staff_user, stock_in_receipt, store, store_inventory, supplier, workflow, workflow_execution,
    workflow_version,
};

pub trait TenantScopedEntity: EntityTrait {
    const ID_COLUMN: Self::Column;
    const TENANT_COLUMN: Self::Column;
}

macro_rules! impl_tenant_scoped {
    ($($entity_mod:ident),* $(,)?) => {
        $(
            impl TenantScopedEntity for $entity_mod::Entity {
                const ID_COLUMN: Self::Column = $entity_mod::Column::Id;
                const TENANT_COLUMN: Self::Column = $entity_mod::Column::TenantId;
            }
        )*
    };
}

impl_tenant_scoped!(
    audit_log,
    campaign,
    idempotency_record,
    loyalty_mission,
    loyalty_rule,
    member,
    member_checkin,
    member_mission_claim,
    order,
    point_ledger_entry,
    pos_bill,
    pos_connector,
    pos_shift,
    pos_webhook_log,
    redemption,
    reward,
    sku,
    staff_user,
    stock_in_receipt,
    store,
    store_inventory,
    supplier,
    workflow,
    workflow_execution,
    workflow_version,
);

#[derive(Debug, Clone)]
pub struct PaginatedItems<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub page: u64,
    pub per_page: u64,
}

pub struct BaseRepository<E: EntityTrait>(PhantomData<E>);

impl<E: EntityTrait> BaseRepository<E> {
    pub fn query() -> Select<E> {
        E::find()
    }

    pub async fn find_by_id<C>(
        db: &C,
        id: <E::PrimaryKey as PrimaryKeyTrait>::ValueType,
    ) -> Result<Option<E::Model>, AppError>
    where
        C: ConnectionTrait,
    {
        Ok(E::find_by_id(id).one(db).await?)
    }

    pub async fn create<C, A>(db: &C, active: A) -> Result<E::Model, AppError>
    where
        C: ConnectionTrait,
        A: ActiveModelTrait<Entity = E> + ActiveModelBehavior + Send,
        E::Model: IntoActiveModel<A>,
    {
        Ok(active.insert(db).await?)
    }

    pub async fn update<C, A>(db: &C, active: A) -> Result<E::Model, AppError>
    where
        C: ConnectionTrait,
        A: ActiveModelTrait<Entity = E> + ActiveModelBehavior + Send,
        E::Model: IntoActiveModel<A>,
    {
        Ok(active.update(db).await?)
    }

    pub async fn paginate<C>(
        db: &C,
        select: Select<E>,
        page: u64,
        per_page: u64,
    ) -> Result<PaginatedItems<E::Model>, AppError>
    where
        C: ConnectionTrait,
        E::Model: Sync,
    {
        let safe_page = page.max(1);
        let safe_per_page = per_page.clamp(1, 100);
        let paginator = select.paginate(db, safe_per_page);
        let total = paginator.num_items().await?;
        let items = paginator.fetch_page(safe_page - 1).await?;
        Ok(PaginatedItems {
            items,
            total,
            page: safe_page,
            per_page: safe_per_page,
        })
    }
}

impl<E: TenantScopedEntity> BaseRepository<E> {
    pub fn query_for_tenant(tenant_id: Uuid) -> Select<E> {
        E::find().filter(E::TENANT_COLUMN.eq(tenant_id))
    }

    pub async fn find_by_id_scoped<C>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Option<E::Model>, AppError>
    where
        C: ConnectionTrait,
    {
        Ok(E::find()
            .filter(E::ID_COLUMN.eq(id))
            .filter(E::TENANT_COLUMN.eq(tenant_id))
            .one(db)
            .await?)
    }

    pub async fn lock_by_id_scoped<C>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> Result<Option<E::Model>, AppError>
    where
        C: ConnectionTrait,
    {
        Ok(E::find()
            .filter(E::ID_COLUMN.eq(id))
            .filter(E::TENANT_COLUMN.eq(tenant_id))
            .lock_exclusive()
            .one(db)
            .await?)
    }

    pub async fn delete_scoped<C>(db: &C, tenant_id: Uuid, id: Uuid) -> Result<u64, AppError>
    where
        C: ConnectionTrait,
    {
        let res = E::delete_many()
            .filter(E::ID_COLUMN.eq(id))
            .filter(E::TENANT_COLUMN.eq(tenant_id))
            .exec(db)
            .await?;
        Ok(res.rows_affected)
    }

    pub async fn count_scoped<C>(db: &C, tenant_id: Uuid) -> Result<u64, AppError>
    where
        C: ConnectionTrait,
        E::Model: Sync,
    {
        Ok(Self::query_for_tenant(tenant_id).count(db).await?)
    }
}

pub fn ilike_any<Col, I>(cols: I, pattern: &str) -> Condition
where
    Col: ColumnTrait,
    I: IntoIterator<Item = Col>,
{
    let mut cond = Condition::any();
    for col in cols {
        cond = cond.add(Expr::col((col.entity_name(), col)).ilike(pattern));
    }
    cond
}
