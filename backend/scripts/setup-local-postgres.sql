-- Run with an existing PostgreSQL administrator using psql.
CREATE ROLE expense_tracker_migrator LOGIN;
\password expense_tracker_migrator
CREATE ROLE expense_tracker_runtime LOGIN;
\password expense_tracker_runtime
CREATE DATABASE personal_expense_tracker OWNER expense_tracker_migrator;
GRANT CONNECT ON DATABASE personal_expense_tracker TO expense_tracker_runtime;
