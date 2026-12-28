CREATE TABLE events(sequence INTEGER PRIMARY KEY, type TEXT NOT NULL, data TEXT NOT NULL CHECK(json_valid(data)));
CREATE TABLE supervisor(
    id INTEGER PRIMARY KEY CHECK(id=1), state TEXT NOT NULL DEFAULT 'stopped', owner INTEGER,
    route TEXT, blocked_route TEXT, executable TEXT, version TEXT, profile TEXT NOT NULL DEFAULT 'no-tools'
);
INSERT INTO supervisor(id) VALUES(1);
CREATE TABLE goals(
    id INTEGER PRIMARY KEY, title TEXT NOT NULL, criteria TEXT NOT NULL,
    state TEXT NOT NULL DEFAULT 'planning', mode TEXT NOT NULL, kind TEXT NOT NULL,
    priority INTEGER NOT NULL, cycle INTEGER NOT NULL DEFAULT 1, plan TEXT, assessment TEXT,
    roster TEXT NOT NULL, workflow TEXT, every_minutes INTEGER, next_run INTEGER
);
CREATE TABLE tasks(
    id INTEGER PRIMARY KEY, title TEXT NOT NULL, state TEXT NOT NULL DEFAULT 'queued',
    goal INTEGER REFERENCES goals(id), cycle INTEGER, acceptance TEXT,
    workflow TEXT CHECK(workflow IS NULL OR json_valid(workflow)),
    generation INTEGER NOT NULL DEFAULT 0, retry_base INTEGER NOT NULL DEFAULT 0,
    evidence TEXT, error TEXT
);
CREATE TABLE dependencies(
    task INTEGER NOT NULL REFERENCES tasks(id), prerequisite INTEGER NOT NULL REFERENCES tasks(id),
    PRIMARY KEY(task,prerequisite), CHECK(prerequisite<task)
);
CREATE TABLE runs(
    task INTEGER NOT NULL REFERENCES tasks(id), generation INTEGER NOT NULL, revision TEXT NOT NULL,
    route TEXT NOT NULL, state TEXT NOT NULL, role TEXT NOT NULL, pid INTEGER, session TEXT,
    PRIMARY KEY(task,generation)
);
CREATE TABLE lead_rounds(
    id INTEGER PRIMARY KEY, cursor INTEGER NOT NULL, snapshot TEXT NOT NULL, route TEXT NOT NULL,
    state TEXT NOT NULL, pid INTEGER, session TEXT, task INTEGER REFERENCES tasks(id),
    goal INTEGER REFERENCES goals(id), cycle INTEGER, role TEXT, reason TEXT
);
CREATE TABLE decisions(
    id INTEGER PRIMARY KEY, task INTEGER NOT NULL, generation INTEGER NOT NULL,
    revision TEXT NOT NULL, instruction TEXT NOT NULL, question TEXT NOT NULL,
    options TEXT NOT NULL CHECK(json_valid(options)), recommendation TEXT, answer TEXT,
    superseded INTEGER NOT NULL DEFAULT 0, FOREIGN KEY(task,generation) REFERENCES runs(task,generation)
);
CREATE UNIQUE INDEX pending_question ON decisions(task) WHERE answer IS NULL AND NOT superseded;
CREATE TABLE discussions(id INTEGER PRIMARY KEY, decision INTEGER NOT NULL REFERENCES decisions(id), comment TEXT NOT NULL);
CREATE TABLE messages(
    id INTEGER PRIMARY KEY, task INTEGER REFERENCES tasks(id), revision TEXT, body TEXT NOT NULL,
    generation INTEGER, round INTEGER REFERENCES lead_rounds(id), CHECK((task IS NULL)=(revision IS NULL))
);
CREATE INDEX messages_scope ON messages(task,revision,id);
CREATE TABLE preferences(role TEXT PRIMARY KEY NOT NULL, model TEXT, workers INTEGER CHECK(workers BETWEEN 1 AND 8));
CREATE TABLE cooldowns(route TEXT PRIMARY KEY, retry_at INTEGER);
CREATE TABLE role_limits(role TEXT PRIMARY KEY, slots INTEGER NOT NULL, model TEXT NOT NULL);
CREATE TABLE agent_sessions(scope TEXT PRIMARY KEY NOT NULL, session TEXT UNIQUE NOT NULL);
CREATE TABLE observations(
    id INTEGER PRIMARY KEY, task INTEGER, generation INTEGER, round INTEGER,
    role TEXT NOT NULL, route TEXT NOT NULL, elapsed_ms INTEGER NOT NULL,
    input_tokens INTEGER, output_tokens INTEGER, cost REAL
);
CREATE VIEW assignments AS
    SELECT t.id, step.value->>'name' AS agent, step.value->>'role' AS template
    FROM tasks t, json_each(t.workflow,'$.steps') step
    WHERE step.value->>'name'=t.workflow->>'step';
CREATE VIEW eligible_tasks AS SELECT t.* FROM tasks t WHERE
    (t.goal IS NOT NULL OR NOT EXISTS(SELECT 1 FROM tasks WHERE state='running'))
    AND NOT EXISTS(SELECT 1 FROM assignments a WHERE a.id=t.id AND (
        EXISTS(SELECT 1 FROM runs WHERE role=a.agent AND state IN ('launching','running')) OR
        (SELECT count(*) FROM assignments peer JOIN tasks p ON p.id=peer.id
         WHERE p.state='running' AND peer.template=a.template) >=
        (SELECT slots FROM role_limits WHERE role=a.template)))
    AND NOT EXISTS(SELECT 1 FROM dependencies d JOIN tasks p ON p.id=d.prerequisite WHERE d.task=t.id AND p.state<>'done')
    AND (t.goal IS NULL OR (
        EXISTS(SELECT 1 FROM goals g WHERE g.id=t.goal AND g.cycle=t.cycle AND g.state='active')
        AND NOT EXISTS(SELECT 1 FROM tasks peer WHERE peer.goal=t.goal AND peer.cycle=t.cycle AND peer.id<>t.id
            AND (peer.state='running' OR (peer.state IN ('waiting','queued') AND json_extract(peer.workflow,'$.started')=1)))
    ));
PRAGMA user_version=13;
