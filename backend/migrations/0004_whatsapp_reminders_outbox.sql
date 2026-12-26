CREATE TABLE whatsapp_settings (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL UNIQUE REFERENCES users(id),
    is_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    phone_number_id TEXT,
    business_account_id TEXT,
    encrypted_access_token TEXT,
    connection_status VARCHAR(30) NOT NULL DEFAULT 'NOT_CONNECTED'
        CHECK (connection_status IN ('NOT_CONNECTED', 'CONNECTED', 'ERROR')),
    notify_on_transaction BOOLEAN NOT NULL DEFAULT FALSE,
    notify_on_payment BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE reminder_settings (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL UNIQUE REFERENCES users(id),
    is_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    delivery_mode VARCHAR(40) NOT NULL DEFAULT 'MANUAL_ONLY'
        CHECK (delivery_mode IN ('MANUAL_ONLY', 'AUTOMATIC_ONLY', 'MANUAL_WITH_AUTO_FALLBACK')),
    fallback_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    fallback_delay_minutes INTEGER NOT NULL DEFAULT 60
        CHECK (fallback_delay_minutes BETWEEN 1 AND 10080),
    reminder_template VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE reminder_jobs (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    customer_id UUID NOT NULL REFERENCES customers(id),
    reminder_type VARCHAR(40) NOT NULL,
    delivery_mode VARCHAR(40) NOT NULL
        CHECK (delivery_mode IN ('MANUAL_ONLY', 'AUTOMATIC_ONLY', 'MANUAL_WITH_AUTO_FALLBACK')),
    status VARCHAR(40) NOT NULL DEFAULT 'PENDING'
        CHECK (status IN (
            'PENDING',
            'MANUAL_OPENED',
            'MANUAL_SENT',
            'AUTO_PROCESSING',
            'AUTO_SENT',
            'DELIVERED',
            'READ',
            'FAILED',
            'CANCELLED'
        )),
    scheduled_at TIMESTAMPTZ,
    manual_opened_at TIMESTAMPTZ,
    manual_confirmed_at TIMESTAMPTZ,
    auto_claimed_at TIMESTAMPTZ,
    auto_sent_at TIMESTAMPTZ,
    provider_message_id TEXT,
    attempt_count INTEGER NOT NULL DEFAULT 0,
    max_attempts INTEGER NOT NULL DEFAULT 5,
    next_retry_at TIMESTAMPTZ,
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_reminder_jobs_pending ON reminder_jobs(status, scheduled_at);
CREATE INDEX idx_reminder_jobs_customer ON reminder_jobs(user_id, customer_id);
CREATE INDEX idx_reminder_jobs_retry ON reminder_jobs(status, next_retry_at);
CREATE INDEX idx_reminder_jobs_user_status ON reminder_jobs(user_id, status, created_at DESC);
CREATE INDEX idx_reminder_jobs_provider_msg ON reminder_jobs(provider_message_id)
    WHERE provider_message_id IS NOT NULL;

CREATE TABLE reminder_job_transactions (
    reminder_job_id UUID NOT NULL REFERENCES reminder_jobs(id) ON DELETE CASCADE,
    transaction_id UUID NOT NULL REFERENCES transactions(id),
    PRIMARY KEY(reminder_job_id, transaction_id)
);

CREATE TABLE reminder_job_attempts (
    id UUID PRIMARY KEY,
    reminder_job_id UUID NOT NULL REFERENCES reminder_jobs(id) ON DELETE CASCADE,
    attempt_number INTEGER NOT NULL,
    http_status INTEGER,
    provider_error_code VARCHAR(50),
    error_message TEXT,
    provider_message_id TEXT,
    is_permanent_failure BOOLEAN NOT NULL DEFAULT FALSE,
    attempted_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_reminder_job_attempts_job ON reminder_job_attempts(reminder_job_id, attempt_number);

CREATE TABLE whatsapp_message_logs (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    customer_id UUID REFERENCES customers(id),
    transaction_id UUID REFERENCES transactions(id),
    reminder_job_id UUID REFERENCES reminder_jobs(id),
    recipient_phone VARCHAR(30) NOT NULL,
    message_type VARCHAR(50) NOT NULL,
    delivery_method VARCHAR(30) NOT NULL
        CHECK (delivery_method IN ('CLICK_TO_CHAT', 'CLOUD_API')),
    template_name VARCHAR(100),
    message_content TEXT,
    status VARCHAR(30) NOT NULL
        CHECK (status IN ('PENDING', 'MANUAL_SENT', 'AUTO_SENT', 'DELIVERED', 'READ', 'FAILED')),
    provider_message_id TEXT,
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_wa_logs_user_created ON whatsapp_message_logs(user_id, created_at DESC);
CREATE INDEX idx_wa_logs_provider_msg ON whatsapp_message_logs(provider_message_id)
    WHERE provider_message_id IS NOT NULL;

CREATE TABLE whatsapp_message_events (
    id UUID PRIMARY KEY,
    event_dedup_key VARCHAR(255) NOT NULL UNIQUE,
    provider_message_id TEXT NOT NULL,
    event_type VARCHAR(50) NOT NULL,
    event_payload JSONB NOT NULL,
    received_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_wa_events_provider_msg ON whatsapp_message_events(provider_message_id);

CREATE TABLE outbox_events (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    event_type VARCHAR(100) NOT NULL,
    aggregate_id UUID NOT NULL,
    payload JSONB NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING'
        CHECK (status IN ('PENDING', 'PROCESSING', 'PROCESSED', 'FAILED')),
    attempt_count INTEGER NOT NULL DEFAULT 0,
    max_attempts INTEGER NOT NULL DEFAULT 5,
    next_retry_at TIMESTAMPTZ,
    error_message TEXT,
    processed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_outbox_pending ON outbox_events(status, next_retry_at, created_at);
CREATE INDEX idx_outbox_user ON outbox_events(user_id, created_at DESC);
