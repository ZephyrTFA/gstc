-- Add migration script here
CREATE TABLE docking_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ship_id TEXT NOT NULL,
    port_id TEXT NOT NULL,
    cargo_manifest TEXT NOT NULL,
    crew_count INTEGER NOT NULL,
    arrival_time DATETIME NOT NULL,
    previous_ports TEXT NOT NULL
);
