use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Invoice::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Invoice::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Invoice::PolicyId).uuid().not_null())
                    .col(ColumnDef::new(Invoice::InvoiceNumber).string().not_null().unique_key())
                    .col(ColumnDef::new(Invoice::InvoiceDate).date().not_null())
                    .col(ColumnDef::new(Invoice::DueDate).date().not_null())
                    .col(ColumnDef::new(Invoice::Status).string().not_null())
                    .col(ColumnDef::new(Invoice::TotalAmount).decimal().not_null())
                    .col(ColumnDef::new(Invoice::CreatedAt).timestamp().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-invoice-policy")
                            .from(Invoice::Table, Invoice::PolicyId)
                            .to(super::m20251120_000001_create_policy_table::Policy::Table, super::m20251120_000001_create_policy_table::Policy::Id)
                            .on_delete(ForeignKeyAction::Cascade)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Invoice::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum Invoice {
    Table,
    Id,
    PolicyId,
    InvoiceNumber,
    InvoiceDate,
    DueDate,
    Status,
    TotalAmount,
    CreatedAt,
}
