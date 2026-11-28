-- Initial GmyBro Schema (PostgreSQL / Neon / Supabase)

CREATE TABLE IF NOT EXISTS app_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    start_weight DOUBLE PRECISION NOT NULL DEFAULT 45.0,
    target_weight_min DOUBLE PRECISION NOT NULL DEFAULT 50.0,
    target_weight_max DOUBLE PRECISION NOT NULL DEFAULT 55.0,
    default_rest_seconds INTEGER NOT NULL DEFAULT 90,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS exercises (
    id TEXT PRIMARY KEY,
    split_key TEXT NOT NULL,
    sort_order INTEGER NOT NULL,
    name_en TEXT NOT NULL,
    name_th TEXT NOT NULL,
    muscle_group TEXT NOT NULL,
    metric_type TEXT NOT NULL CHECK (metric_type IN ('reps', 'hold_seconds')),
    per_side BOOLEAN NOT NULL DEFAULT FALSE,
    target_sets INTEGER NOT NULL,
    target_min INTEGER NOT NULL,
    target_max INTEGER NOT NULL,
    tiers JSONB NOT NULL DEFAULT '[]'::jsonb,
    current_tier_index INTEGER NOT NULL DEFAULT 0,
    notes TEXT NOT NULL DEFAULT '',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_exercises_split ON exercises (split_key, sort_order);

CREATE TABLE IF NOT EXISTS workout_logs (
    id TEXT PRIMARY KEY,
    workout_date DATE NOT NULL,
    split_key TEXT NOT NULL,
    exercise_id TEXT NOT NULL REFERENCES exercises(id) ON DELETE CASCADE,
    tier_index INTEGER NOT NULL,
    tier_name TEXT NOT NULL,
    sets_data JSONB NOT NULL DEFAULT '[]'::jsonb,
    fatigue TEXT NOT NULL CHECK (fatigue IN ('easy', 'good', 'exhausted')),
    completed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_workout_logs_date ON workout_logs (workout_date DESC);
CREATE INDEX IF NOT EXISTS idx_workout_logs_exercise_date ON workout_logs (exercise_id, workout_date DESC);

CREATE TABLE IF NOT EXISTS nutrition_checklist_items (
    id TEXT PRIMARY KEY,
    label TEXT NOT NULL,
    item_type TEXT NOT NULL CHECK (item_type IN ('boolean', 'scoops')),
    sort_order INTEGER NOT NULL,
    active BOOLEAN NOT NULL DEFAULT TRUE,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS nutrition_logs (
    log_date DATE PRIMARY KEY,
    checked_item_ids JSONB NOT NULL DEFAULT '[]'::jsonb,
    gainer_scoops INTEGER NOT NULL DEFAULT 0,
    protein_snacks TEXT NOT NULL DEFAULT '',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS weight_logs (
    id TEXT PRIMARY KEY,
    log_date DATE NOT NULL UNIQUE,
    weight_kg DOUBLE PRECISION NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_weight_logs_date ON weight_logs (log_date ASC);
