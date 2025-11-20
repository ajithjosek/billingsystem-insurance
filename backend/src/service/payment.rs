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
use crate::entity::{payment, invoice, policy};
use std::str::FromStr;

#[derive(Deserialize)]
pub struct ProcessPaymentRequest {
    pub policy_id: Uuid,
    pub invoice_id: Option<Uuid>,
    pub amount: BigDecimal,
    pub payment_method_id: String, // Stripe PaymentMethod ID
}

#[derive(Serialize)]
pub struct PaymentResponse {
    pub id: Uuid,
    pub status: String,
    pub transaction_id: String,
}

pub async fn process_payment(
    State(db): State<DatabaseConnection>,
    Json(payload): Json<ProcessPaymentRequest>,
) -> Result<Json<PaymentResponse>, (StatusCode, String)> {
    // 1. Validate Policy
    let policy = policy::Entity::find_by_id(payload.policy_id)
        .one(&db)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "Policy not found".to_string()))?;

    // 2. Validate Invoice (if provided)
    if let Some(inv_id) = payload.invoice_id {
        let _invoice = invoice::Entity::find_by_id(inv_id)
            .one(&db)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .ok_or((StatusCode::NOT_FOUND, "Invoice not found".to_string()))?;
    }

    // 3. Call Stripe API (Mock for now, real integration requires secret key)
    // In a real app, we would use the stripe crate here:
    // let client = stripe::Client::new("sk_test_...");
    // let payment_intent = stripe::PaymentIntent::create(&client, ...).await;
    
    // Simulating Stripe success
    let stripe_payment_id = format!("ch_{}", Uuid::new_v4().simple());
    let payment_status = "succeeded";

    // 4. Record Payment in DB
    let new_payment = payment::ActiveModel {
        id: Set(Uuid::new_v4()),
        policy_id: Set(policy.id),
        invoice_id: Set(payload.invoice_id),
        payment_method: Set("credit_card".to_string()),
        payment_gateway_ref: Set(Some(stripe_payment_id.clone())),
        amount: Set(payload.amount),
        payment_date: Set(chrono::Local::now().date_naive()),
        status: Set(payment_status.to_string()),
        created_at: Set(chrono::Local::now().naive_utc()),
    };

    let inserted_payment = new_payment.insert(&db).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    // 5. Update Invoice Status if fully paid (simplified logic)
    if let Some(inv_id) = payload.invoice_id {
        // TODO: Check total payments vs invoice amount
        // For now, just mark as Paid
        let mut invoice: invoice::ActiveModel = invoice::Entity::find_by_id(inv_id)
            .one(&db)
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .unwrap()
            .into();
        
        invoice.status = Set("Paid".to_string());
        invoice.update(&db).await.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    }

    Ok(Json(PaymentResponse {
        id: inserted_payment.id,
        status: inserted_payment.status,
        transaction_id: stripe_payment_id,
    }))
}
