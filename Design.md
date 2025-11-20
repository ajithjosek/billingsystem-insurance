# P&C Insurance Billing System - Rust Backend + React Frontend Design

**Version:** 1.0
**Date:** November 20, 2025

This design leverages Rust for its **performance**, **memory safety**, and **concurrency** in the backend, and React for its **component-based architecture** and **rich ecosystem** in the frontend. The system will be built as a **microservices architecture** with a **REST API** and **GraphQL** for flexibility.

---

## 1. System Architecture Overview

```
┌─────────────────────────────────────────────────────────────────────┐
│                        Frontend Layer                              │
├─────────────────────────────────────────────────────────────────────┤
│ React SPA (Billing Portal) ──────────────► API Gateway (Traefik)    │
│ React Admin Dashboard ────────────────────►                          │
│ React Agent Portal ───────────────────────►                          │
└─────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────┐
│                        Backend Services                            │
├─────────────────────────────────────────────────────────────────────┤
│  Billing Service (Rust) ────► PostgreSQL ────► Redis (Cache)       │
│  Payment Service (Rust) ────► Stripe/ACH Gateway                    │
│  Policy Service (Rust) ────► Kafka ────► Event Store               │
│  Notification Service (Rust) ────► SES/SMS Gateway                  │
│  Reporting Service (Rust) ────► ClickHouse ────► Grafana           │
└─────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────┐
│                        Infrastructure                              │
├─────────────────────────────────────────────────────────────────────┤
│ Kubernetes (K8s) ────► Docker ────► PostgreSQL ────► Redis         │
│ Traefik (Ingress) ────► Cert-Manager ────► Vault (Secrets)         │
└─────────────────────────────────────────────────────────────────────┘
```

---

## 2. Backend (Rust) Design

### 2.1 Tech Stack
- **Framework:** `Axum` (async web framework) or `Actix-web`
- **Database ORM:** `SeaORM` (async, type-safe)
- **Database:** `PostgreSQL` (primary), `Redis` (caching)
- **Message Queue:** `Kafka` or `RabbitMQ` (for events)
- **Event Store:** `EventStoreDB` or `Kafka Streams`
- **Authentication:** `JWT` with `jsonwebtoken` crate
- **Logging:** `tracing` crate
- **Testing:** `tokio::test`, `sqlx-test`

### 2.2 Service Structure (Microservices)

#### 2.2.1 Billing Service
```rust
// crates: axum, sea-orm, tokio, serde, uuid, chrono, bigdecimal
use axum::{Router, routing::get, extract::Path, Json};
use sea_orm::{DatabaseConnection, EntityTrait};
use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct AppState {
    db: DatabaseConnection,
    redis_client: redis::Client,
}

// Entities (from SeaORM)
mod entity {
    pub mod invoice;
    pub mod payment;
    pub mod policy;
    pub mod adjustment;
}

// Handlers
async fn get_invoice(
    Path(invoice_id): Path<String>,
    state: axum::extract::State<AppState>,
) -> Result<Json<Invoice>, AppError> {
    // Fetch from DB, cache in Redis
    todo!()
}

async fn create_invoice(
    Json(payload): Json<CreateInvoiceRequest>,
    state: axum::extract::State<AppState>,
) -> Result<Json<Invoice>, AppError> {
    // Business logic: calculate premium, apply discounts, generate invoice
    // Publish event to Kafka
    todo!()
}

// Main app setup
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/invoices/:id", get(get_invoice))
        .route("/invoices", post(create_invoice))
        .with_state(state)
}
```

#### 2.2.2 Payment Service
```rust
// Handles payment processing, refunds, allocation
use axum::extract::State;
use stripe::{Client, PaymentIntent};

pub struct PaymentService {
    stripe_client: Client,
    billing_client: BillingServiceClient, // gRPC or HTTP
}

impl PaymentService {
    async fn process_payment(&self, payment_data: PaymentRequest) -> Result<Payment, PaymentError> {
        // Call Stripe API
        // Update billing system via gRPC
        // Publish payment event
        todo!()
    }
}
```

#### 2.2.3 Policy Service
```rust
// Integrates with core policy system
use axum::extract::State;

pub struct PolicyService {
    policy_api_client: PolicyApiClient, // External system
}

async fn get_policy_for_billing(
    Path(policy_id): Path<String>,
    State(state): State<AppState>,
) -> Result<Json<PolicyForBilling>, AppError> {
    // Fetch policy data, calculate premium, return for billing
    todo!()
}
```

### 2.3 Database Schema (SeaORM Migrations)
```sql
-- Using SQLX for migrations
-- 001_create_invoices.sql
CREATE TABLE invoices (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    policy_id UUID NOT NULL,
    invoice_number VARCHAR(30) UNIQUE NOT NULL,
    total_amount DECIMAL(12,2),
    status VARCHAR(20) DEFAULT 'issued',
    due_date DATE NOT NULL,
    created_at TIMESTAMP DEFAULT NOW(),
    FOREIGN KEY (policy_id) REFERENCES policies(id)
);
```

### 2.4 Event-Driven Architecture
```rust
// Using Kafka for events
use rdkafka::{ClientConfig, producer::FutureProducer};

pub struct EventPublisher {
    producer: FutureProducer,
}

impl EventPublisher {
    async fn publish_invoice_created(&self, invoice: Invoice) -> Result<(), KafkaError> {
        // Serialize and send to Kafka topic
        todo!()
    }
}
```

### 2.5 Security & Authentication
```rust
use axum::{
    middleware::{from_fn},
    extract::Request,
    http::StatusCode,
};
use jsonwebtoken::{decode, Validation};

async fn auth_middleware(
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Extract JWT, validate, attach user context
    todo!()
}
```

---

## 3. Frontend (React) Design

### 3.1 Tech Stack
- **Framework:** `React 18` + `TypeScript`
- **State Management:** `Zustand` or `Redux Toolkit`
- **UI Components:** `Mantine UI` or `Chakra UI`
- **API Client:** `React Query` (TanStack Query) + `Axios`
- **Forms:** `React Hook Form` + `Yup` for validation
- **Build Tool:** `Vite` (fast bundling)
- **Authentication:** `Auth0` or custom JWT handling

### 3.2 Project Structure
```
frontend/
├── src/
│   ├── components/           # Reusable UI components
│   │   ├── InvoiceCard.tsx
│   │   ├── PaymentForm.tsx
│   │   └── ...
│   ├── pages/               # Route components
│   │   ├── Dashboard.tsx
│   │   ├── Invoices.tsx
│   │   ├── Payments.tsx
│   │   └── ...
│   ├── hooks/               # Custom hooks (useInvoice, usePayment)
│   ├── services/            # API calls (axios, react-query)
│   │   ├── invoiceService.ts
│   │   ├── paymentService.ts
│   │   └── ...
│   ├── store/               # Zustand stores
│   ├── types/               # TypeScript interfaces
│   ├── utils/               # Helpers (formatCurrency, formatDate)
│   └── App.tsx
├── public/
├── package.json
└── vite.config.ts
```

### 3.3 Example React Component (Invoice List)
```tsx
// pages/Invoices.tsx
import { useQuery } from '@tanstack/react-query';
import { invoiceService } from '../services/invoiceService';
import { InvoiceCard } from '../components/InvoiceCard';

interface Invoice {
  id: string;
  invoiceNumber: string;
  amount: number;
  dueDate: string;
  status: 'paid' | 'overdue' | 'pending';
}

const InvoicesPage = () => {
  const { data: invoices, isLoading, error } = useQuery({
    queryKey: ['invoices'],
    queryFn: invoiceService.getInvoices,
  });

  if (isLoading) return <div>Loading...</div>;
  if (error) return <div>Error loading invoices</div>;

  return (
    <div>
      <h1>Outstanding Invoices</h1>
      {invoices?.map((invoice) => (
        <InvoiceCard key={invoice.id} invoice={invoice} />
      ))}
    </div>
  );
};
```
