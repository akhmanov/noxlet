ALTER TABLE supervisor ADD COLUMN lead_enabled INTEGER NOT NULL DEFAULT 0;
ALTER TABLE runs ADD COLUMN role TEXT NOT NULL DEFAULT 'analyst';

CREATE TABLE lead_rounds (
    id INTEGER PRIMARY KEY,
    cursor INTEGER NOT NULL,
    snapshot TEXT NOT NULL,
    route TEXT NOT NULL,
    state TEXT NOT NULL,
    pid INTEGER,
    session TEXT,
    task INTEGER REFERENCES tasks(id),
    role TEXT,
    reason TEXT
);
PRAGMA user_version=3;
