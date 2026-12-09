## ADDED Requirements

### Requirement: Automatic Backend Missing-CAS Name Ledger
The system catalog database (`cas_catalog.db`) SHALL maintain a `cas_missing_names` table that silently records any valid CAS number lacking a Chinese name whenever queried via the CAS input lookup or compliance evaluation commands, increments hit counts without duplicating rows, and automatically marks entries `RESOLVED` once a Chinese name is supplied via manual override or catalog synchronization, with zero frontend UI prompts.

#### Scenario: Missing valid CAS is recorded silently and auto-resolved upon naming
- **WHEN** a user inputs a valid CAS number not present in `cas_catalog`
- **THEN** the backend silently upserts it into `cas_missing_names` with `status = 'PENDING'` and incremented `hit_count`, rejects invalid CAS strings, and automatically transitions the row to `RESOLVED` when a Chinese name is subsequently saved or synced.
