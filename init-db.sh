#!/bin/bash
set -e

# Create additional databases
psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname "$POSTGRES_DB" <<-EOSQL
    CREATE DATABASE transactions;
    GRANT ALL PRIVILEGES ON DATABASE transactions TO dodo;
EOSQL

echo "Additional databases created successfully"