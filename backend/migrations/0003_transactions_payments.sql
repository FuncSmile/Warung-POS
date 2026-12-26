CREATE TABLE transactions (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    customer_id UUID REFERENCES customers(id),
    transaction_number VARCHAR(50) NOT NULL,
    transaction_type VARCHAR(20) NOT NULL
        CHECK (transaction_type IN ('CASH', 'CREDIT')),
    total_amount BIGINT NOT NULL CHECK (total_amount >= 0),
    payment_status VARCHAR(20) NOT NULL
        CHECK (payment_status IN ('UNPAID', 'PARTIAL', 'PAID')),
    transaction_status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE'
        CHECK (transaction_status IN ('ACTIVE', 'VOIDED')),
    notes TEXT,
    void_reason TEXT,
    voided_at TIMESTAMPTZ,
    voided_by UUID REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, transaction_number)
);

CREATE INDEX idx_transactions_user_created ON transactions(user_id, created_at DESC);
CREATE INDEX idx_transactions_user_customer_status ON transactions(user_id, customer_id, payment_status);
CREATE INDEX idx_transactions_user_tx_status ON transactions(user_id, transaction_status);
CREATE INDEX idx_transactions_user_type ON transactions(user_id, transaction_type);

CREATE TABLE transaction_items (
    id UUID PRIMARY KEY,
    transaction_id UUID NOT NULL REFERENCES transactions(id),
    product_id UUID REFERENCES products(id),
    product_name VARCHAR(150) NOT NULL,
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    unit_price BIGINT NOT NULL CHECK (unit_price >= 0),
    subtotal BIGINT NOT NULL CHECK (subtotal >= 0)
);

CREATE INDEX idx_transaction_items_tx ON transaction_items(transaction_id);
CREATE INDEX idx_transaction_items_product ON transaction_items(product_id);

CREATE TABLE transaction_payments (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    transaction_id UUID NOT NULL REFERENCES transactions(id),
    amount BIGINT NOT NULL CHECK (amount > 0),
    payment_method VARCHAR(30) NOT NULL
        CHECK (payment_method IN ('CASH', 'BANK_TRANSFER', 'QRIS', 'OTHER')),
    notes TEXT,
    paid_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_transaction_payments_user_paid ON transaction_payments(user_id, paid_at DESC);
CREATE INDEX idx_transaction_payments_tx ON transaction_payments(transaction_id);

-- Preserves immutable payment history when a paid transaction is voided (BR-005).
CREATE TABLE transaction_payment_adjustments (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    transaction_id UUID NOT NULL REFERENCES transactions(id),
    adjustment_type VARCHAR(30) NOT NULL
        CHECK (adjustment_type IN ('VOID_REFUND', 'RECONCILIATION')),
    amount BIGINT NOT NULL CHECK (amount > 0),
    reason TEXT NOT NULL,
    created_by UUID NOT NULL REFERENCES users(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_payment_adjustments_tx ON transaction_payment_adjustments(transaction_id);
CREATE INDEX idx_payment_adjustments_user ON transaction_payment_adjustments(user_id, created_at DESC);

CREATE TABLE idempotency_keys (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    endpoint VARCHAR(150) NOT NULL,
    idempotency_key VARCHAR(128) NOT NULL,
    request_hash VARCHAR(64) NOT NULL,
    response_status INTEGER NOT NULL,
    response_body JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, endpoint, idempotency_key)
);

CREATE INDEX idx_idempotency_created ON idempotency_keys(created_at);
