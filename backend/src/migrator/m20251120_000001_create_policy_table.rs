use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Policy::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Policy::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Policy::PolicyNumber).string().not_null().unique_key())
                    .col(ColumnDef::new(Policy::Status).string().not_null())
                    .col(ColumnDef::new(Policy::EffectiveDate).date().not_null())
                    .col(ColumnDef::new(Policy::ExpirationDate).date().not_null())
                    .col(ColumnDef::new(Policy::PolicyType).string().not_null())
                    .col(ColumnDef::new(Policy::BillingMethod).string().not_null())
                    .col(ColumnDef::new(Policy::BillingFrequency).string().not_null())
                    .col(ColumnDef::new(Policy::CreatedAt).timestamp().not_null())
                    .col(ColumnDef::new(Policy::UpdatedAt).timestamp().not_null())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Policy::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum Policy {
    Table,
    Id,
    PolicyNumber,
    Status,
    EffectiveDate,
    ExpirationDate,
    PolicyType,
    BillingMethod,
    BillingFrequency,
    CreatedAt,
    UpdatedAt,
}
