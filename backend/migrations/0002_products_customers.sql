CREATE TABLE categories (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    name VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, name)
);

CREATE INDEX idx_categories_user ON categories(user_id);

CREATE TABLE products (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    category_id UUID REFERENCES categories(id),
    name VARCHAR(150) NOT NULL,
    selling_price BIGINT NOT NULL CHECK (selling_price >= 0),
    cost_price BIGINT CHECK (cost_price >= 0),
    stock INTEGER CHECK (stock >= 0),
    image_url TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_products_user_name ON products(user_id, name);
CREATE INDEX idx_products_user_category ON products(user_id, category_id);
CREATE INDEX idx_products_user_active ON products(user_id, is_active);

CREATE TABLE customers (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    name VARCHAR(150) NOT NULL,
    phone VARCHAR(30),
    whatsapp_phone VARCHAR(30),
    whatsapp_opt_in BOOLEAN NOT NULL DEFAULT FALSE,
    whatsapp_opt_in_source VARCHAR(100),
    whatsapp_opt_in_at TIMESTAMPTZ,
    whatsapp_opt_out_at TIMESTAMPTZ,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_customers_user_name ON customers(user_id, name);
CREATE INDEX idx_customers_user_active ON customers(user_id, is_active);
CREATE INDEX idx_customers_user_wa_phone ON customers(user_id, whatsapp_phone);
