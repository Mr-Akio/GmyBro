-- Allow soft-archiving replaced exercises without cascading-deleting historical workout logs.
ALTER TABLE exercises
    ADD COLUMN IF NOT EXISTS active BOOLEAN NOT NULL DEFAULT TRUE;
