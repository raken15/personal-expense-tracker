-- Currency precision is pinned to the SIX ISO 4217 List One snapshot
-- published 2026-09-17. Non-currency funds, entries without minor units,
-- and codes whose precision is outside the product's 0/2/3 rule are excluded.
CREATE FUNCTION iso4217_minor_unit(currency_code text)
RETURNS smallint
LANGUAGE sql
IMMUTABLE
STRICT
AS $$
    SELECT CASE currency_code
        WHEN 'AED' THEN 2
        WHEN 'AFN' THEN 2
        WHEN 'ALL' THEN 2
        WHEN 'AMD' THEN 2
        WHEN 'AOA' THEN 2
        WHEN 'ARS' THEN 2
        WHEN 'AUD' THEN 2
        WHEN 'AWG' THEN 2
        WHEN 'AZN' THEN 2
        WHEN 'BAM' THEN 2
        WHEN 'BBD' THEN 2
        WHEN 'BDT' THEN 2
        WHEN 'BHD' THEN 3
        WHEN 'BIF' THEN 0
        WHEN 'BMD' THEN 2
        WHEN 'BND' THEN 2
        WHEN 'BOB' THEN 2
        WHEN 'BOV' THEN 2
        WHEN 'BRL' THEN 2
        WHEN 'BSD' THEN 2
        WHEN 'BTN' THEN 2
        WHEN 'BWP' THEN 2
        WHEN 'BYN' THEN 2
        WHEN 'BZD' THEN 2
        WHEN 'CAD' THEN 2
        WHEN 'CDF' THEN 2
        WHEN 'CHE' THEN 2
        WHEN 'CHF' THEN 2
        WHEN 'CHW' THEN 2
        WHEN 'CLP' THEN 0
        WHEN 'CNY' THEN 2
        WHEN 'COP' THEN 2
        WHEN 'COU' THEN 2
        WHEN 'CRC' THEN 2
        WHEN 'CUP' THEN 2
        WHEN 'CVE' THEN 2
        WHEN 'CZK' THEN 2
        WHEN 'DJF' THEN 0
        WHEN 'DKK' THEN 2
        WHEN 'DOP' THEN 2
        WHEN 'DZD' THEN 2
        WHEN 'EGP' THEN 2
        WHEN 'ERN' THEN 2
        WHEN 'ETB' THEN 2
        WHEN 'EUR' THEN 2
        WHEN 'FJD' THEN 2
        WHEN 'FKP' THEN 2
        WHEN 'GBP' THEN 2
        WHEN 'GEL' THEN 2
        WHEN 'GHS' THEN 2
        WHEN 'GIP' THEN 2
        WHEN 'GMD' THEN 2
        WHEN 'GNF' THEN 0
        WHEN 'GTQ' THEN 2
        WHEN 'GYD' THEN 2
        WHEN 'HKD' THEN 2
        WHEN 'HNL' THEN 2
        WHEN 'HTG' THEN 2
        WHEN 'HUF' THEN 2
        WHEN 'IDR' THEN 2
        WHEN 'ILS' THEN 2
        WHEN 'INR' THEN 2
        WHEN 'IQD' THEN 3
        WHEN 'IRR' THEN 2
        WHEN 'ISK' THEN 0
        WHEN 'JMD' THEN 2
        WHEN 'JOD' THEN 3
        WHEN 'JPY' THEN 0
        WHEN 'KES' THEN 2
        WHEN 'KGS' THEN 2
        WHEN 'KHR' THEN 2
        WHEN 'KMF' THEN 0
        WHEN 'KPW' THEN 2
        WHEN 'KRW' THEN 0
        WHEN 'KWD' THEN 3
        WHEN 'KYD' THEN 2
        WHEN 'KZT' THEN 2
        WHEN 'LAK' THEN 2
        WHEN 'LBP' THEN 2
        WHEN 'LKR' THEN 2
        WHEN 'LRD' THEN 2
        WHEN 'LSL' THEN 2
        WHEN 'LYD' THEN 3
        WHEN 'MAD' THEN 2
        WHEN 'MDL' THEN 2
        WHEN 'MGA' THEN 2
        WHEN 'MKD' THEN 2
        WHEN 'MMK' THEN 2
        WHEN 'MNT' THEN 2
        WHEN 'MOP' THEN 2
        WHEN 'MRU' THEN 2
        WHEN 'MUR' THEN 2
        WHEN 'MVR' THEN 2
        WHEN 'MWK' THEN 2
        WHEN 'MXN' THEN 2
        WHEN 'MXV' THEN 2
        WHEN 'MYR' THEN 2
        WHEN 'MZN' THEN 2
        WHEN 'NAD' THEN 2
        WHEN 'NGN' THEN 2
        WHEN 'NIO' THEN 2
        WHEN 'NOK' THEN 2
        WHEN 'NPR' THEN 2
        WHEN 'NZD' THEN 2
        WHEN 'OMR' THEN 3
        WHEN 'PAB' THEN 2
        WHEN 'PEN' THEN 2
        WHEN 'PGK' THEN 2
        WHEN 'PHP' THEN 2
        WHEN 'PKR' THEN 2
        WHEN 'PLN' THEN 2
        WHEN 'PYG' THEN 0
        WHEN 'QAR' THEN 2
        WHEN 'RON' THEN 2
        WHEN 'RSD' THEN 2
        WHEN 'RUB' THEN 2
        WHEN 'RWF' THEN 0
        WHEN 'SAR' THEN 2
        WHEN 'SBD' THEN 2
        WHEN 'SCR' THEN 2
        WHEN 'SDG' THEN 2
        WHEN 'SEK' THEN 2
        WHEN 'SGD' THEN 2
        WHEN 'SHP' THEN 2
        WHEN 'SLE' THEN 2
        WHEN 'SOS' THEN 2
        WHEN 'SRD' THEN 2
        WHEN 'SSP' THEN 2
        WHEN 'STN' THEN 2
        WHEN 'SVC' THEN 2
        WHEN 'SYP' THEN 2
        WHEN 'SZL' THEN 2
        WHEN 'THB' THEN 2
        WHEN 'TJS' THEN 2
        WHEN 'TMT' THEN 2
        WHEN 'TND' THEN 3
        WHEN 'TOP' THEN 2
        WHEN 'TRY' THEN 2
        WHEN 'TTD' THEN 2
        WHEN 'TWD' THEN 2
        WHEN 'TZS' THEN 2
        WHEN 'UAH' THEN 2
        WHEN 'UGX' THEN 0
        WHEN 'USD' THEN 2
        WHEN 'USN' THEN 2
        WHEN 'UYI' THEN 0
        WHEN 'UYU' THEN 2
        WHEN 'UZS' THEN 2
        WHEN 'VED' THEN 2
        WHEN 'VES' THEN 2
        WHEN 'VND' THEN 0
        WHEN 'VUV' THEN 0
        WHEN 'WST' THEN 2
        WHEN 'XAD' THEN 2
        WHEN 'XAF' THEN 0
        WHEN 'XCD' THEN 2
        WHEN 'XCG' THEN 2
        WHEN 'XOF' THEN 0
        WHEN 'XPF' THEN 0
        WHEN 'YER' THEN 2
        WHEN 'ZAR' THEN 2
        WHEN 'ZMW' THEN 2
        WHEN 'ZWG' THEN 2
        ELSE NULL
    END::smallint
$$;

CREATE TABLE app_users (
    id uuid PRIMARY KEY,
    email_normalized text UNIQUE,
    status text NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'disabled')),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CHECK (email_normalized IS NULL OR length(email_normalized) > 0)
);

CREATE TABLE external_identities (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES app_users(id) ON DELETE RESTRICT,
    issuer text NOT NULL CHECK (length(issuer) > 0),
    subject text NOT NULL CHECK (length(subject) > 0),
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (issuer, subject),
    UNIQUE (id, user_id)
);

CREATE TABLE categories (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES app_users(id) ON DELETE RESTRICT,
    name text NOT NULL CHECK (length(name) BETWEEN 1 AND 80 AND name = btrim(name)),
    name_normalized text NOT NULL CHECK (length(name_normalized) BETWEEN 1 AND 80),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    deleted_at timestamptz,
    UNIQUE (id, user_id)
);

CREATE UNIQUE INDEX categories_active_name_per_user
    ON categories (user_id, name_normalized)
    WHERE deleted_at IS NULL;

CREATE TABLE transactions (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES app_users(id) ON DELETE RESTRICT,
    category_id uuid,
    category_name_snapshot text,
    kind text NOT NULL CHECK (kind IN ('income', 'expense')),
    amount numeric NOT NULL CHECK (
        amount >= 0.001
        AND amount <= 999999999999.999
        AND scale(amount) <= 3
    ),
    currency text NOT NULL CHECK (length(currency) = 3),
    occurred_at timestamptz NOT NULL,
    description text CHECK (description IS NULL OR char_length(description) <= 500),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    deleted_at timestamptz,
    UNIQUE (id, user_id),
    CONSTRAINT transactions_supported_currency CHECK (
        iso4217_minor_unit(currency) IS NOT NULL
        AND amount = trunc(amount, iso4217_minor_unit(currency))
    ),
    CONSTRAINT transactions_category_owned_by_user
        FOREIGN KEY (category_id, user_id)
        REFERENCES categories (id, user_id)
        ON DELETE RESTRICT,
    CHECK ((category_id IS NULL) = (category_name_snapshot IS NULL)),
    CHECK (category_name_snapshot IS NULL OR char_length(category_name_snapshot) <= 80)
);

CREATE INDEX transactions_owner_occurred_at_id
    ON transactions (user_id, occurred_at DESC, id DESC)
    WHERE deleted_at IS NULL;

CREATE FUNCTION touch_updated_at()
RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$;

CREATE TRIGGER app_users_touch_updated_at
    BEFORE UPDATE ON app_users FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
CREATE TRIGGER categories_touch_updated_at
    BEFORE UPDATE ON categories FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
CREATE TRIGGER transactions_touch_updated_at
    BEFORE UPDATE ON transactions FOR EACH ROW EXECUTE FUNCTION touch_updated_at();
