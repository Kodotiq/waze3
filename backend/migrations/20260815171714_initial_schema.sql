-- Add migration script here
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE device (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    fingerprint TEXT NOT NULL UNIQUE,
    first_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    model_name TEXT
);

CREATE TABLE license (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    license_key TEXT NOT NULL UNIQUE,
    owner_name TEXT NOT NULL,
    owner_phone TEXT,
    plan_type TEXT NOT NULL DEFAULT 'monthly',
    status TEXT NOT NULL DEFAULT 'active',
    device_id UUID REFERENCES device(id),
    starts_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT valid_plan_type
        CHECK (plan_type IN ('monthly', 'yearly')),

    CONSTRAINT valid_license_status
        CHECK (status IN ('active', 'suspended', 'expired'))
);

CREATE TABLE app_user (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    license_id UUID NOT NULL UNIQUE REFERENCES license(id),
    username TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    full_name TEXT NOT NULL,
    phone TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE product (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name TEXT NOT NULL,
    unit TEXT NOT NULL DEFAULT 'unit',
    selling_price NUMERIC(10,2) NOT NULL,
    cost_price NUMERIC(10,2),
    active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT positive_selling_price
        CHECK (selling_price >= 0),

    CONSTRAINT positive_cost_price
        CHECK (cost_price IS NULL OR cost_price >= 0)
);

CREATE TABLE daily_stock (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES app_user(id),
    product_id UUID NOT NULL REFERENCES product(id),
    stock_date DATE NOT NULL,
    opening_qty INTEGER NOT NULL DEFAULT 0,
    restocked_qty INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    UNIQUE (user_id, product_id, stock_date),

    CONSTRAINT positive_opening_qty
        CHECK (opening_qty >= 0),

    CONSTRAINT positive_restocked_qty
        CHECK (restocked_qty >= 0)
);

CREATE TABLE buyer (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    phone TEXT,
    shop_location_lat NUMERIC(9,6),
    shop_location_lng NUMERIC(9,6),
    notes TEXT,
    created_by UUID NOT NULL REFERENCES app_user(id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE ticket (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES app_user(id),
    buyer_id UUID NOT NULL REFERENCES buyer(id),
    ticket_date DATE NOT NULL,
    ticket_time TIME NOT NULL,
    total_amount NUMERIC(10,2) NOT NULL,
    payment_status TEXT NOT NULL DEFAULT 'paid',
    printed BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT valid_payment_status
        CHECK (payment_status IN ('paid', 'credit')),

    CONSTRAINT positive_ticket_total
        CHECK (total_amount >= 0)
);

CREATE TABLE ticket_item (
    id UUID PRIMARY KEY,
    ticket_id UUID NOT NULL
        REFERENCES ticket(id)
        ON DELETE CASCADE,

    product_id UUID NOT NULL REFERENCES product(id),
    quantity INTEGER NOT NULL,
    unit_price NUMERIC(10,2) NOT NULL,
    line_total NUMERIC(10,2) NOT NULL,

    CONSTRAINT positive_quantity
        CHECK (quantity > 0),

    CONSTRAINT positive_unit_price
        CHECK (unit_price >= 0),

    CONSTRAINT positive_line_total
        CHECK (line_total >= 0)
);

CREATE TABLE stats_snapshot (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES app_user(id),
    period_type TEXT NOT NULL,
    period_key TEXT NOT NULL,
    total_revenue NUMERIC(12,2) NOT NULL DEFAULT 0,
    total_qty_sold INTEGER NOT NULL DEFAULT 0,
    total_gain NUMERIC(12,2) NOT NULL DEFAULT 0,
    remaining_stock INTEGER NOT NULL DEFAULT 0,
    computed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    UNIQUE (user_id, period_type, period_key),

    CONSTRAINT valid_period_type
        CHECK (period_type IN ('day', 'week', 'month', 'year'))
);

CREATE INDEX idx_ticket_user_date
    ON ticket(user_id, ticket_date);

CREATE INDEX idx_ticket_buyer
    ON ticket(buyer_id);

CREATE INDEX idx_daily_stock_user_date
    ON daily_stock(user_id, stock_date);

CREATE INDEX idx_buyer_created_by
    ON buyer(created_by);