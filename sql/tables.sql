CREATE EXTENSION pgautograph;

CREATE TABLE companies (
    "id" INTEGER PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    "name" TEXT
);

CREATE TABLE persons (
    "id" INTEGER PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    "name" TEXT,
    "company_id" INTEGER REFERENCES companies("id")
);

CREATE TABLE accounts (
    "number" INTEGER PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    "account_type" TEXT,
    "person_id" INTEGER REFERENCES persons("id"),
    "company_id" INTEGER REFERENCES companies("id")
);

CREATE TABLE transactions (
    "id" BIGINT PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    "date" TIMESTAMPTZ NOT NULL DEFAULT now(),
    "amount" DECIMAL(19,4) NOT NULL DEFAULT 00.0000,
    "from_account" INTEGER REFERENCES accounts("number"),
    "to_account" INTEGER REFERENCES accounts("number")
    CONSTRAINT "no_self_transaction" CHECK (from_account != to_account)
);