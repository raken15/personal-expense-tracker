-- Keep normal API credentials read/write-only while allowing the migration
-- role to create later tables with the same runtime privileges by default.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'expense_tracker_runtime') THEN
        EXECUTE 'GRANT CONNECT ON DATABASE ' || quote_ident(current_database()) || ' TO expense_tracker_runtime';
        EXECUTE 'GRANT USAGE ON SCHEMA public TO expense_tracker_runtime';
        EXECUTE 'GRANT SELECT, INSERT, UPDATE ON ALL TABLES IN SCHEMA public TO expense_tracker_runtime';
        EXECUTE 'ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT, INSERT, UPDATE ON TABLES TO expense_tracker_runtime';
    END IF;
END
$$;
