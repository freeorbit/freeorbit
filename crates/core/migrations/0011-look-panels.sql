-- Chunk CH-85: Solid panels (APP-26.15, D-DS-206, D-APP-167). 'glass' draws
-- the look's sky and glass; 'solid' turns them off. A new install and an
-- existing one start on 'glass'; Reset to defaults puts 'glass' back.
-- Undo: ALTER TABLE app_setting DROP COLUMN look_panels;

ALTER TABLE app_setting ADD COLUMN look_panels TEXT NOT NULL DEFAULT 'glass'
    CHECK (look_panels IN ('glass', 'solid'));
