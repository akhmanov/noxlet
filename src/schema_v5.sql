CREATE TABLE goals (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    criteria TEXT NOT NULL
);
CREATE TABLE missions (
    id INTEGER PRIMARY KEY,
    goal INTEGER NOT NULL REFERENCES goals(id),
    workflow TEXT NOT NULL CHECK(json_valid(workflow)),
    remaining INTEGER NOT NULL CHECK(remaining BETWEEN 0 AND 10),
    enabled INTEGER NOT NULL DEFAULT 1,
    ready INTEGER NOT NULL DEFAULT 1,
    last_result TEXT NOT NULL DEFAULT 'pending',
    reason TEXT
);
ALTER TABLE tasks ADD COLUMN mission INTEGER REFERENCES missions(id);
ALTER TABLE tasks ADD COLUMN restricted INTEGER NOT NULL DEFAULT 0;
ALTER TABLE lead_rounds ADD COLUMN mission INTEGER REFERENCES missions(id);
ALTER TABLE supervisor ADD COLUMN profile TEXT NOT NULL DEFAULT 'trusted';
CREATE TABLE discussions (
    id INTEGER PRIMARY KEY,
    decision INTEGER NOT NULL REFERENCES decisions(id),
    comment TEXT NOT NULL
);
CREATE TABLE cooldowns (route TEXT PRIMARY KEY, retry_at INTEGER);
INSERT INTO cooldowns(route) SELECT blocked_route FROM supervisor WHERE blocked_route IS NOT NULL;
CREATE TABLE workspaces (
    task INTEGER PRIMARY KEY REFERENCES tasks(id),
    base TEXT NOT NULL,
    path TEXT NOT NULL UNIQUE
);
PRAGMA user_version=5;
