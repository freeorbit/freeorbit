-- Chunk CH-52: an install that passed the privacy promise before 0008 starts
-- its 30 days now, so the support card does not come at once (D-APP-149).
-- Undo: UPDATE app_state SET first_run_at = NULL;

UPDATE app_state SET first_run_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
    WHERE (SELECT is_privacy_accepted FROM app_setting WHERE id = 1) = 1;
