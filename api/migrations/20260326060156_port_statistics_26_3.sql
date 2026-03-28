-- Add migration script here
CREATE TABLE ports (
    name TEXT PRIMARY KEY NOT NULL,
    safe_count INTEGER NOT NULL DEFAULT 0,
    suspicious_count INTEGER NOT NULL DEFAULT 0,
    last_updated DATETIME NOT NULL DEFAULT (datetime('now')),
    prior_port_counts TEXT NOT NULL DEFAULT '{}'
);
