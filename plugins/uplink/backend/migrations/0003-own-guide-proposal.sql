-- Chunk 37s: an own guide saved from a side-panel proposal keeps when it was
-- saved, so Add to shipped catalog can offer it with that day as its checked
-- date, and say when it was edited since (GM-41, D-GM-160, D-GM-163,
-- D-GM-178). Null: a guide written by hand. Edited since: updated_at is
-- later. Cannot be undone without losing which guides came from a proposal.

ALTER TABLE own_guide ADD COLUMN proposal_saved_at TEXT
    CONSTRAINT check_own_guide_proposal_saved_at
    CHECK (proposal_saved_at IS NULL OR proposal_saved_at LIKE '____-__-__T__:__:__Z');
