-- Persist Duolingo-style gamification state (streak freezes, claimed quests, gems spent)
ALTER TABLE app_settings
    ADD COLUMN IF NOT EXISTS game_state JSONB NOT NULL DEFAULT '{}'::jsonb;
