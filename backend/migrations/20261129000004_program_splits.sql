-- Support dynamic AI-designed workout splits in app_settings.
ALTER TABLE app_settings
    ADD COLUMN IF NOT EXISTS program_splits JSONB NOT NULL DEFAULT '[]'::jsonb;
