CREATE TABLE scans (
    id TEXT PRIMARY KEY,
    started_at TEXT NOT NULL,
    completed_at TEXT NOT NULL,
    status TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    total_files INTEGER NOT NULL,
    total_bytes TEXT NOT NULL,
    duplicate_bytes TEXT NOT NULL,
    potential_savings TEXT NOT NULL,
    savings_complete INTEGER NOT NULL,
    stats_json TEXT NOT NULL
);
CREATE TABLE roots (
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    ordinal INTEGER NOT NULL,
    path_json TEXT NOT NULL,
    PRIMARY KEY(scan_id, kind, ordinal)
);
CREATE TABLE directories (
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    ordinal INTEGER NOT NULL,
    path_json TEXT NOT NULL,
    PRIMARY KEY(scan_id, ordinal)
);
CREATE TABLE files (
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    id INTEGER NOT NULL,
    path_json TEXT NOT NULL,
    name_json TEXT NOT NULL,
    size TEXT NOT NULL,
    modified_at TEXT,
    identity_json TEXT,
    partial_hash TEXT,
    full_hash TEXT,
    status TEXT NOT NULL,
    error_json TEXT,
    PRIMARY KEY(scan_id, id)
);
CREATE TABLE duplicate_groups (
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    id INTEGER NOT NULL,
    size TEXT NOT NULL,
    full_hash TEXT NOT NULL,
    verification TEXT NOT NULL,
    copy_count INTEGER NOT NULL,
    physical_copy_count INTEGER,
    duplicate_bytes TEXT NOT NULL,
    potential_savings TEXT,
    PRIMARY KEY(scan_id, id)
);
CREATE TABLE group_files (
    scan_id TEXT NOT NULL,
    group_id INTEGER NOT NULL,
    file_id INTEGER NOT NULL,
    PRIMARY KEY(scan_id, group_id, file_id),
    FOREIGN KEY(scan_id, group_id) REFERENCES duplicate_groups(scan_id, id) ON DELETE CASCADE,
    FOREIGN KEY(scan_id, file_id) REFERENCES files(scan_id, id) ON DELETE CASCADE
);
CREATE TABLE scan_errors (
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    ordinal INTEGER NOT NULL,
    issue_json TEXT NOT NULL,
    PRIMARY KEY(scan_id, ordinal)
);
PRAGMA user_version = 1;
