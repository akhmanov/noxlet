ALTER TABLE tasks ADD COLUMN generation INTEGER NOT NULL DEFAULT 0;
ALTER TABLE tasks ADD COLUMN evidence TEXT;
ALTER TABLE tasks ADD COLUMN error TEXT;

CREATE TABLE runs (
    task INTEGER NOT NULL REFERENCES tasks(id),
    generation INTEGER NOT NULL,
    revision TEXT NOT NULL,
    route TEXT NOT NULL,
    state TEXT NOT NULL,
    pid INTEGER,
    session TEXT,
    PRIMARY KEY(task, generation)
);

CREATE TABLE decisions (
    id INTEGER PRIMARY KEY,
    task INTEGER NOT NULL REFERENCES tasks(id),
    generation INTEGER NOT NULL,
    revision TEXT NOT NULL,
    instruction TEXT NOT NULL,
    question TEXT NOT NULL,
    options TEXT NOT NULL CHECK (json_valid(options)),
    recommendation TEXT,
    answer TEXT,
    superseded INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY(task, generation) REFERENCES runs(task, generation)
);
CREATE UNIQUE INDEX pending_question ON decisions(task) WHERE answer IS NULL AND NOT superseded;

CREATE TABLE supervisor (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    owner INTEGER,
    state TEXT NOT NULL DEFAULT 'stopped',
    route TEXT,
    blocked_route TEXT,
    executable TEXT,
    version TEXT
);
INSERT INTO supervisor(id) VALUES (1);
PRAGMA user_version = 2;
