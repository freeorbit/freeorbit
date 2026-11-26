-- Chunk CH-41: merge a store scanned before 0005, as a finished scan merges
-- one (`store::merge_parts`, GM-43.1). Parts share a name, blind to ASCII
-- capitals here, and a domain label; the part with more mail leads, then the
-- one whose first mail came first (D-GM-206), then the key. The next
-- finished scan applies the whole rule, a known row leading (SEC-112) and
-- capitals of any script (D-GM-205). The leads go through an indexed
-- temporary table, so each row's lookup is one probe (PERF-084).
-- Undone by setting every `merged_into_id` back to null.

CREATE TEMP TABLE merge_lead AS
SELECT service.id AS id,
       first_value(service.id) OVER (
           PARTITION BY lower(trim(service_scan.name)),
                        substr(service.organization, 1, instr(service.organization, '.') - 1)
           ORDER BY service_scan.message_count DESC,
                    service_scan.first_on IS NULL, service_scan.first_on,
                    service.organization
       ) AS lead
FROM service JOIN service_scan ON service_scan.service_id = service.id
WHERE service_scan.source = 'archive' AND service.is_kept_apart = 0
  AND (service_scan.message_count >= 2 OR EXISTS
       (SELECT 1 FROM service_kind WHERE service_kind.service_id = service.id));

CREATE UNIQUE INDEX temp.index_merge_lead_on_id ON merge_lead (id);

UPDATE service SET merged_into_id = (SELECT lead FROM merge_lead WHERE merge_lead.id = service.id)
WHERE id IN (SELECT id FROM merge_lead WHERE lead <> id);

DROP TABLE merge_lead;
