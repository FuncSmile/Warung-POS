ALTER TABLE whatsapp_settings
    ADD COLUMN IF NOT EXISTS provider VARCHAR(30) NOT NULL DEFAULT 'FONNTE'
        CHECK (provider IN ('FONNTE', 'META_CLOUD_API'));

ALTER TABLE whatsapp_message_logs
    DROP CONSTRAINT IF EXISTS whatsapp_message_logs_delivery_method_check;

ALTER TABLE whatsapp_message_logs
    ADD CONSTRAINT whatsapp_message_logs_delivery_method_check
        CHECK (delivery_method IN ('CLICK_TO_CHAT', 'CLOUD_API', 'FONNTE'));
