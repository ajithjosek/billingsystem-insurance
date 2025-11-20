use axum::{
    extract::State,
    Json,
    http::StatusCode,
};
use sea_orm::*;
use serde::{Deserialize, Serialize};
use chrono::NaiveDate;
use bigdecimal::BigDecimal;
use uuid::Uuid;
use crate::entity::{invoice, policy};

#[derive(Deserialize)]
pub struct CreateInvoiceRequest {
    pub policy_id: Uuid,
    pub amount: BigDecimal,
    pub due_date: NaiveDate,
}

#[derive(Serialize)]
pub struct InvoiceResponse {
    pub id: Uuid,
    pub invoice_number: String,
    pub status: String,
}

pub async fn create_invoice(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<CreateInvoiceRequest>,
) -> Result<Json<InvoiceResponse>, (StatusCode, String)> {
    // 1. Verify policy exists
    let policy = policy::Entity::find_by_id(payload.policy_id)
        .one(&db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Policy not found".to_string()))?;

    // 2. Generate Invoice Number (simple random for now)
    let invoice_number = format!("INV-{}", Uuid::new_v4().simple().to_string()[..8].to_uppercase());

    // 3. Create Invoice
    let new_invoice = invoice::ActiveModel {
        id: Set(Uuid::new_v4()),
        policy_id: Set(policy.id),
        invoice_number: Set(invoice_number.clone()),
        invoice_date: Set(chrono::Local::now().date_naive()),
        due_date: Set(payload.due_date),
        status: Set("Issued".to_string()),
        total_amount: Set(payload.amount),
        created_at: Set(chrono::Local::now().naive_utc()),
    };

    let inserted_invoice = new_invoice.insert(&db).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(InvoiceResponse {
        id: inserted_invoice.id,
        invoice_number: inserted_invoice.invoice_number,
        status: inserted_invoice.status,
    }))
}
