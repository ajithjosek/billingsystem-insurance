use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Payment::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Payment::Id)
                            .uuid()
                            .not_null()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Payment::InvoiceId).uuid().null())
                    .col(ColumnDef::new(Payment::PolicyId).uuid().not_null())
                    .col(ColumnDef::new(Payment::PaymentMethod).string().not_null())
                    .col(ColumnDef::new(Payment::PaymentGatewayRef).string().null())
                    .col(ColumnDef::new(Payment::Amount).decimal().not_null())
                    .col(ColumnDef::new(Payment::PaymentDate).date().not_null())
                    .col(ColumnDef::new(Payment::Status).string().not_null())
                    .col(ColumnDef::new(Payment::CreatedAt).timestamp().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-payment-invoice")
                            .from(Payment::Table, Payment::InvoiceId)
                            .to(super::m20251120_000002_create_invoice_table::Invoice::Table, super::m20251120_000002_create_invoice_table::Invoice::Id)
                            .on_delete(ForeignKeyAction::SetNull)
                            .on_update(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .name("fk-payment-policy")
                            .from(Payment::Table, Payment::PolicyId)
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
            .drop_table(Table::drop().table(Payment::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
pub enum Payment {
    Table,
    Id,
    InvoiceId,
    PolicyId,
    PaymentMethod,
    PaymentGatewayRef,
    Amount,
    PaymentDate,
    Status,
    CreatedAt,
}
