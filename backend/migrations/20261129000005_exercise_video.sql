-- Optional custom YouTube form-demo URL per exercise
ALTER TABLE exercises
    ADD COLUMN IF NOT EXISTS video_url TEXT NOT NULL DEFAULT '';
