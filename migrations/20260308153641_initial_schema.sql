CREATE TABLE tenants (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL,
    api_key     TEXT NOT NULL UNIQUE,
    api_secret  TEXT NOT NULL,
    inn         TEXT,
    is_active   BOOLEAN NOT NULL DEFAULT true,
    settings    JSONB NOT NULL DEFAULT '{}',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE spic_mappings (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id   UUID NOT NULL REFERENCES tenants(id),
    product_id  TEXT NOT NULL,
    spic_code   TEXT NOT NULL,
    product_name TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(tenant_id, product_id)
);

CREATE INDEX idx_spic_mappings_tenant ON spic_mappings(tenant_id);

CREATE TABLE receipts (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       UUID NOT NULL REFERENCES tenants(id),
    external_id     TEXT,
    idempotency_key TEXT,
    status          TEXT NOT NULL DEFAULT 'pending'
                    CHECK (status IN (
                        'pending','enriched','signed',
                        'submitted','failed','expired'
                    )),
    raw_input       JSONB NOT NULL,
    enriched_data   JSONB,
    fiscal_sign     TEXT,
    qr_code_url     TEXT,
    receipt_number  TEXT,
    ofd_response    JSONB,
    retry_count     INT NOT NULL DEFAULT 0,
    max_retries     INT NOT NULL DEFAULT 10,
    last_error      TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    submitted_at    TIMESTAMPTZ,
    expires_at      TIMESTAMPTZ,
    UNIQUE(tenant_id, idempotency_key)
);

CREATE INDEX idx_receipts_retry
    ON receipts(status, expires_at)
    WHERE status = 'failed' AND retry_count < max_retries;

CREATE INDEX idx_receipts_tenant_created
    ON receipts(tenant_id, created_at DESC);

CREATE INDEX idx_receipts_external
    ON receipts(tenant_id, external_id);

CREATE TABLE spic_catalog (
    code        TEXT PRIMARY KEY,
    name_uz     TEXT NOT NULL,
    name_ru     TEXT,
    category    TEXT,
    unit        TEXT,
    is_active   BOOLEAN NOT NULL DEFAULT true,
    synced_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_spic_name_uz
    ON spic_catalog USING gin(to_tsvector('simple', name_uz));

CREATE TABLE audit_log (
    id          BIGSERIAL PRIMARY KEY,
    receipt_id  UUID REFERENCES receipts(id),
    tenant_id   UUID REFERENCES tenants(id),
    action      TEXT NOT NULL,
    details     JSONB,
    ip_address  INET,
    user_agent  TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
