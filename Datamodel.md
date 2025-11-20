# Logical Data Model: P&C Insurance Billing System

**Version:** 1.0
**Date:** November 20, 2025

This model is **normalized** (primarily 3NF), **entity-relationship focused**, and **independent of any specific DBMS** or implementation technology.

---

## 1. Core Domain Entities

### 1.1 Policy
Represents an active or historical insurance policy.
```plaintext
Policy
────────────────────────────────────────────
policy_id               PK (UUID or BIGINT)
policy_number           VARCHAR(30) NOT NULL, UNIQUE
policy_status           VARCHAR(20) — e.g., 'Active', 'Cancelled', 'Expired'
effective_date          DATE
expiration_date         DATE
policy_type             VARCHAR(20) — e.g., 'Auto', 'Homeowners', 'Commercial'
insured_id              FK → Insured(insured_id)
agent_id                FK → Agent(agent_id)
agency_id               FK → Agency(agency_id)
billing_method          VARCHAR(15) — 'Direct Bill', 'Agency Bill'
billing_frequency       VARCHAR(15) — 'Monthly', 'Quarterly', etc.
created_at              TIMESTAMP
updated_at              TIMESTAMP
```

### 1.2 Insured (Policyholder)
The individual or business holding the policy.
```plaintext
Insured
────────────────────────────────────────────
insured_id              PK
first_name              VARCHAR(50)
last_name               VARCHAR(50)
business_name           VARCHAR(100) — for commercial policies
email                   VARCHAR(100)
phone                   VARCHAR(20)
address_line1           VARCHAR(100)
address_line2           VARCHAR(100)
city                    VARCHAR(50)
state                   CHAR(2)
postal_code             VARCHAR(10)
country                 VARCHAR(30)
is_business             BOOLEAN
created_at              TIMESTAMP
```

### 1.3 Agent & Agency
```plaintext
Agent
────────────────────────────────────────────
agent_id                PK
agent_code              VARCHAR(20) UNIQUE
first_name              VARCHAR(50)
last_name               VARCHAR(50)
email                   VARCHAR(100)
phone                   VARCHAR(20)
agency_id               FK → Agency(agency_id)

Agency
────────────────────────────────────────────
agency_id               PK
agency_code             VARCHAR(20) UNIQUE
agency_name             VARCHAR(100)
address, phone, email   ...
commission_rate         DECIMAL(5,4) — e.g., 0.1250 = 12.5%
billing_model           VARCHAR(15) — 'Agency Bill', 'Commission Only'
```

---

## 2. Billing & Financial Entities

### 2.1 Billing Schedule
Defines when invoices are due (derived from policy terms).
```plaintext
BillingSchedule
────────────────────────────────────────────
schedule_id             PK
policy_id               FK → Policy(policy_id)
billing_frequency       VARCHAR(15)
installment_count       INT
first_due_date          DATE
is_active               BOOLEAN
```

### 2.2 Invoice
Represents a bill issued to the customer.
```plaintext
Invoice
────────────────────────────────────────────
invoice_id              PK
invoice_number          VARCHAR(30) UNIQUE
policy_id               FK → Policy(policy_id)
schedule_id             FK → BillingSchedule(schedule_id)
invoice_date            DATE
due_date                DATE
status                  VARCHAR(20) — 'Issued', 'Paid', 'Overdue', 'Cancelled'
total_premium           DECIMAL(12,2)
total_taxes             DECIMAL(12,2)
total_fees              DECIMAL(12,2)
total_amount_due        DECIMAL(12,2)
currency_code           CHAR(3) — e.g., 'USD'
issued_via              VARCHAR(10) — 'Email', 'Mail', 'Portal'
created_at              TIMESTAMP
```

### 2.3 InvoiceLineItem
Breaks down invoice components.
```plaintext
InvoiceLineItem
────────────────────────────────────────────
line_item_id            PK
invoice_id              FK → Invoice(invoice_id)
coverage_type           VARCHAR(30) — e.g., 'Collision', 'Dwelling'
base_premium            DECIMAL(10,2)
discount_amount         DECIMAL(10,2)
surcharge_amount        DECIMAL(10,2)
tax_amount              DECIMAL(10,2)
description             VARCHAR(255)
```

### 2.4 Payment
Records a payment received.
```plaintext
Payment
────────────────────────────────────────────
payment_id              PK
payment_number          VARCHAR(50) UNIQUE
invoice_id              FK → Invoice(invoice_id) — nullable for overpayments
policy_id               FK → Policy(policy_id)
payment_method          VARCHAR(20) — 'ACH', 'CreditCard', 'Check', 'Cash'
payment_gateway_ref     VARCHAR(100) — e.g., Stripe charge ID
amount                  DECIMAL(12,2)
payment_date            DATE
status                  VARCHAR(15) — 'Processed', 'Failed', 'Pending', 'Refunded'
processor_fee           DECIMAL(8,2)
created_at              TIMESTAMP
```

### 2.5 PaymentAllocation
Links payments to one or more invoices (supports partial/over payments).
```plaintext
PaymentAllocation
────────────────────────────────────────────
allocation_id           PK
payment_id              FK → Payment(payment_id)
invoice_id              FK → Invoice(invoice_id)
allocated_amount        DECIMAL(12,2)
created_at              TIMESTAMP
```

### 2.6 Adjustment
Records manual or system-driven adjustments (credits, write-offs, corrections).
```plaintext
Adjustment
────────────────────────────────────────────
adjustment_id           PK
policy_id               FK → Policy(policy_id)
invoice_id              FK → Invoice(invoice_id) — nullable
adjustment_type         VARCHAR(20) — 'Credit', 'WriteOff', 'Correction'
reason_code             VARCHAR(20)
amount                  DECIMAL(12,2)
description             TEXT
created_by              VARCHAR(50) — user ID
created_at              TIMESTAMP
is_applied              BOOLEAN
```

### 2.7 Refund
```plaintext
Refund
────────────────────────────────────────────
refund_id               PK
original_payment_id     FK → Payment(payment_id)
policy_id               FK → Policy(policy_id)
refund_amount           DECIMAL(12,2)
refund_method           VARCHAR(20) — 'Original', 'Check', 'ACH'
status                  VARCHAR(15) — 'Requested', 'Processed', 'Failed'
refund_date             DATE
reason                  VARCHAR(100)
created_at              TIMESTAMP
```

---

## 3. Collections & Delinquency

### 3.1 DelinquencyTracking
Tracks overdue status and grace periods.
```plaintext
DelinquencyTracking
────────────────────────────────────────────
tracking_id             PK
policy_id               FK → Policy(policy_id)
invoice_id              FK → Invoice(invoice_id)
days_overdue            INT
grace_period_end        DATE
last_dunning_level      INT — 0=none, 1=email, 2=sms, 3=call
last_dunning_date       DATE
status                  VARCHAR(20) — 'In Grace', 'Past Grace', 'Cancelled'
updated_at              TIMESTAMP
```

### 3.2 DunningEvent
Log of collection outreach.
```plaintext
DunningEvent
────────────────────────────────────────────
event_id                PK
tracking_id             FK → DelinquencyTracking(tracking_id)
event_type              VARCHAR(20) — 'Email', 'SMS', 'Call', 'Letter'
template_used           VARCHAR(50)
sent_at                 TIMESTAMP
status                  VARCHAR(15) — 'Sent', 'Failed', 'Acknowledged'
notes                   TEXT
```

---

## 4. Commission & Agency Billing

### 4.1 CommissionStatement
```plaintext
CommissionStatement
────────────────────────────────────────────
statement_id            PK
agent_id                FK → Agent(agent_id)
agency_id               FK → Agency(agency_id)
statement_period_start  DATE
statement_period_end    DATE
total_premium           DECIMAL(14,2)
commission_rate         DECIMAL(5,4)
commission_amount       DECIMAL(12,2)
status                  VARCHAR(15) — 'Pending', 'Paid', 'Disputed'
generated_at            TIMESTAMP
```

### 4.2 CommissionDetail
```plaintext
CommissionDetail
────────────────────────────────────────────
detail_id               PK
statement_id            FK → CommissionStatement(statement_id)
policy_id               FK → Policy(policy_id)
premium_amount          DECIMAL(12,2)
commission_amount       DECIMAL(12,2)
```

---

## 5. Regulatory & Tax

### 5.1 TaxJurisdiction
```plaintext
TaxJurisdiction
────────────────────────────────────────────
jurisdiction_id         PK
state                   CHAR(2)
county                  VARCHAR(50)
city                    VARCHAR(50)
tax_code                VARCHAR(20)
premium_tax_rate        DECIMAL(6,5)
sales_tax_rate          DECIMAL(6,5)
effective_date          DATE
expiry_date             DATE — for historical rate tracking
```

### 5.2 InvoiceTax
```plaintext
InvoiceTax
────────────────────────────────────────────
tax_id                  PK
invoice_id              FK → Invoice(invoice_id)
jurisdiction_id         FK → TaxJurisdiction(jurisdiction_id)
tax_type                VARCHAR(20) — 'PremiumTax', 'SalesTax', 'FireDistrictFee'
tax_rate                DECIMAL(6,5)
taxable_amount          DECIMAL(12,2)
tax_amount              DECIMAL(12,2)
```

---

## 6. User & Audit

### 6.1 User
```plaintext
User
────────────────────────────────────────────
user_id                 PK
username                VARCHAR(50) UNIQUE
full_name               VARCHAR(100)
role                    VARCHAR(30) — 'BillingAgent', 'CSR', 'Admin'
email                   VARCHAR(100)
is_active               BOOLEAN
```

### 6.2 AuditLog
```plaintext
AuditLog
────────────────────────────────────────────
log_id                  PK
user_id                 FK → User(user_id) — nullable for system events
entity_type             VARCHAR(30) — 'Invoice', 'Payment', 'Policy'
entity_id               VARCHAR(50) — e.g., invoice_id as string
action                  VARCHAR(20) — 'CREATE', 'UPDATE', 'DELETE', 'APPLY_REFUND'
old_values              JSON
new_values              JSON
timestamp               TIMESTAMP
ip_address              VARCHAR(45)
```

---

## 7. Portal & Communication

### 7.1 NotificationPreference
```plaintext
NotificationPreference
────────────────────────────────────────────
insured_id              FK → Insured(insured_id) — PK
invoice_delivery        VARCHAR(10) — 'Email', 'Mail', 'Portal'
payment_reminders       BOOLEAN
dunning_sms_opt_in      BOOLEAN
```

---

## Key Relationships Summary

| From Entity             | To Entity              | Cardinality | Notes |
|------------------------|------------------------|-------------|-------|
| Policy                 | Insured                | M:1         | One insured per policy |
| Policy                 | Agent / Agency         | M:1         |       |
| Policy                 | BillingSchedule        | 1:M         | One policy → many installments |
| BillingSchedule        | Invoice                | 1:M         | Each installment → one invoice |
| Invoice                | InvoiceLineItem        | 1:M         |       |
| Invoice                | PaymentAllocation      | 1:M         | One invoice → many payments |
| Payment                | PaymentAllocation      | 1:M         | One payment → multiple invoices |
| Invoice                → DelinquencyTracking   | 1:1 or 1:0  | Only if overdue |
| Policy                 → CommissionStatement   | 1:M         |       |
| Invoice                → InvoiceTax           | 1:M         | Multiple tax lines per invoice |
