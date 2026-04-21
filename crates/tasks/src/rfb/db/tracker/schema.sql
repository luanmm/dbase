-----
-- 0. Pragma / Database Configuration
-----

PRAGMA journal_mode = WAL;
PRAGMA page_size = 4096;
PRAGMA foreign_keys = ON;

-----
-- 1. Update Cycles (month directories tracked from WebDAV)
-----

CREATE TABLE IF NOT EXISTS update_cycles (
    cycle_id TEXT PRIMARY KEY,          -- e.g. "2024-03" extracted from directory name
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'processing', 'processed', 'skipped')),
    checked_at TEXT,                    -- ISO-8601 timestamp when WebDAV was checked
    swap_at TEXT                        -- ISO-8601 timestamp when blue-green swap occurred
) STRICT;

-----
-- 2. Archive Files (individual ZIP tracking inside each cycle)
-----

CREATE TABLE IF NOT EXISTS archive_files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    cycle_id TEXT NOT NULL,
    filename TEXT NOT NULL,             -- e.g. "Empresas0.zip"
    file_type TEXT NOT NULL,            -- derived from prefix: Empresas, Estabelecimentos, Socios, Cnaes, etc.
    file_index INTEGER,                 -- numeric suffix (NULL for non-numbered files like Cnaes.zip)
    size_bytes INTEGER,                 -- file size reported by WebDAV
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'processing', 'processed')),
    processed_at TEXT,                  -- ISO-8601 timestamp when file processing finished
    FOREIGN KEY (cycle_id) REFERENCES update_cycles(cycle_id) ON DELETE CASCADE,
    UNIQUE (cycle_id, filename)
) STRICT;

-----
-- 3. Indexes
-----

-- Quickly find the most recent pending cycle
CREATE INDEX IF NOT EXISTS idx_update_cycles_status ON update_cycles(status);

-- Find all files for a given cycle, ordered by filename
CREATE INDEX IF NOT EXISTS idx_archive_files_cycle ON archive_files(cycle_id, status);

-- Find all pending files across all cycles (resume after interruption)
CREATE INDEX IF NOT EXISTS idx_archive_files_pending ON archive_files(status, cycle_id);
