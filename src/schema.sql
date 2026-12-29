CREATE TABLE events(sequence INTEGER PRIMARY KEY, type TEXT NOT NULL, data TEXT NOT NULL CHECK(json_valid(data)));
CREATE TABLE supervisor(
    id INTEGER PRIMARY KEY CHECK(id=1), state TEXT NOT NULL DEFAULT 'stopped', owner INTEGER,
    route TEXT, blocked_route TEXT, adapters TEXT NOT NULL DEFAULT '{}', profile TEXT NOT NULL DEFAULT 'no-tools'
);
INSERT INTO supervisor(id) VALUES(1);
CREATE TABLE threads(id INTEGER PRIMARY KEY, title TEXT NOT NULL, general INTEGER UNIQUE);
CREATE TABLE participants(thread INTEGER REFERENCES threads, member TEXT NOT NULL, subscribed INTEGER NOT NULL DEFAULT 0, PRIMARY KEY(thread,member));
CREATE TABLE posts(
    id INTEGER PRIMARY KEY, thread INTEGER NOT NULL REFERENCES threads, sender TEXT NOT NULL,
    kind TEXT NOT NULL, body TEXT NOT NULL, reply_to INTEGER REFERENCES posts,
    origin INTEGER REFERENCES jobs, generation INTEGER, revision TEXT, scope INTEGER REFERENCES jobs, request_key TEXT UNIQUE,
    request_hash TEXT
);
CREATE INDEX conversation ON posts(thread,id);
CREATE TABLE jobs(
    id INTEGER PRIMARY KEY, title TEXT NOT NULL, state TEXT NOT NULL DEFAULT 'queued',
    queued_ms INTEGER NOT NULL DEFAULT (CAST(unixepoch('subsec')*1000 AS INTEGER)),
    body TEXT, instruction TEXT GENERATED ALWAYS AS (title || coalesce(char(10) || body,'')) VIRTUAL,
    thread INTEGER NOT NULL REFERENCES threads, delivery INTEGER REFERENCES posts, subscribed INTEGER NOT NULL DEFAULT 0,
    assignment TEXT NOT NULL CHECK(json_valid(assignment)),
    member TEXT GENERATED ALWAYS AS (assignment->>'name') STORED,
    approval INTEGER NOT NULL DEFAULT 0,
    generation INTEGER NOT NULL DEFAULT 0, retry_base INTEGER NOT NULL DEFAULT 0,
    evidence TEXT, error TEXT,
    parent INTEGER REFERENCES jobs(id), root INTEGER REFERENCES jobs(id), parent_generation INTEGER,
    depth INTEGER NOT NULL DEFAULT 0, synthesis INTEGER NOT NULL DEFAULT 0,
    max_runs INTEGER NOT NULL DEFAULT 20, max_depth INTEGER NOT NULL DEFAULT 5,
    UNIQUE(delivery,member),
    FOREIGN KEY(parent,parent_generation) REFERENCES runs(task,generation),
    CHECK((parent IS NULL)=(parent_generation IS NULL)), CHECK(parent IS NULL OR parent<id)
);
CREATE INDEX task_tree ON jobs(root);
CREATE TRIGGER mark_requeue AFTER UPDATE OF state ON jobs WHEN NEW.state='queued' AND OLD.state<>'queued'
BEGIN
    UPDATE jobs SET queued_ms=CAST(unixepoch('subsec')*1000 AS INTEGER) WHERE id=NEW.id;
END;
CREATE INDEX task_children ON jobs(parent,parent_generation);
CREATE TABLE waits(task INTEGER REFERENCES jobs, target INTEGER PRIMARY KEY REFERENCES jobs);
CREATE TABLE receipts(task INTEGER REFERENCES jobs, revision TEXT NOT NULL, operation TEXT NOT NULL,
    key TEXT NOT NULL, fingerprint TEXT NOT NULL, response TEXT NOT NULL,
    PRIMARY KEY(task,revision,operation,key));
CREATE TABLE dependencies(task INTEGER REFERENCES jobs, prerequisite INTEGER REFERENCES jobs, PRIMARY KEY(task,prerequisite), CHECK(prerequisite<task));
CREATE TABLE schedules(original INTEGER PRIMARY KEY REFERENCES jobs, last INTEGER NOT NULL REFERENCES jobs, minutes INTEGER NOT NULL, due INTEGER NOT NULL);
CREATE TABLE records(
    id INTEGER PRIMARY KEY, task INTEGER REFERENCES jobs, thread INTEGER REFERENCES threads,
    author TEXT NOT NULL,title TEXT NOT NULL, reason TEXT NOT NULL, alternatives TEXT NOT NULL,
    supersedes INTEGER UNIQUE REFERENCES records, generation INTEGER
);
CREATE TABLE runs(
    task INTEGER NOT NULL REFERENCES jobs(id), generation INTEGER NOT NULL, revision TEXT NOT NULL,
    route TEXT NOT NULL, state TEXT NOT NULL, member TEXT NOT NULL, pid INTEGER, session TEXT, intent TEXT,
    resume_reserved INTEGER NOT NULL DEFAULT 0,
    queue_ms INTEGER, retry INTEGER NOT NULL DEFAULT 0, prompt_trace TEXT,
    PRIMARY KEY(task,generation)
);
CREATE TABLE decisions(
    id INTEGER PRIMARY KEY, task INTEGER NOT NULL, generation INTEGER NOT NULL,
    revision TEXT NOT NULL, instruction TEXT NOT NULL, question TEXT NOT NULL,
    options TEXT NOT NULL CHECK(json_valid(options)), recommendation TEXT, answer TEXT,
    superseded INTEGER NOT NULL DEFAULT 0, gate INTEGER NOT NULL DEFAULT 0, FOREIGN KEY(task,generation) REFERENCES runs(task,generation)
);
CREATE UNIQUE INDEX pending_question ON decisions(task) WHERE answer IS NULL AND NOT superseded;
CREATE TABLE discussions(id INTEGER PRIMARY KEY, decision INTEGER NOT NULL REFERENCES decisions(id), comment TEXT NOT NULL);
CREATE TABLE preferences(member TEXT PRIMARY KEY NOT NULL, model TEXT, workers INTEGER CHECK(workers BETWEEN 1 AND 8));
CREATE TABLE cooldowns(route TEXT PRIMARY KEY, retry_at INTEGER);
CREATE TABLE routes(member TEXT PRIMARY KEY, model TEXT);
CREATE TABLE agent_sessions(scope TEXT PRIMARY KEY NOT NULL, session TEXT UNIQUE NOT NULL);
CREATE TABLE observations(
    id INTEGER PRIMARY KEY, task INTEGER, generation INTEGER, adapter TEXT NOT NULL,
    member TEXT NOT NULL, route TEXT NOT NULL, elapsed_ms INTEGER NOT NULL,
    input_tokens INTEGER, output_tokens INTEGER, cost REAL,
    step_trace TEXT, command_trace TEXT, UNIQUE(task,generation)
);
CREATE VIEW eligible_jobs AS SELECT j.* FROM jobs j WHERE NOT EXISTS(
    SELECT 1 FROM dependencies d JOIN jobs p ON d.prerequisite=p.id WHERE d.task=j.id AND p.state<>'done') AND NOT EXISTS(
    SELECT 1 FROM runs WHERE member=j.member AND state IN ('launching','running'));
CREATE TABLE series(
    id INTEGER PRIMARY KEY, request_key TEXT NOT NULL UNIQUE, fingerprint TEXT NOT NULL,
    original INTEGER NOT NULL UNIQUE REFERENCES jobs, ceiling INTEGER NOT NULL CHECK(ceiling>0),
    expires INTEGER NOT NULL, cadence INTEGER NOT NULL, report_due INTEGER NOT NULL,
    observed INTEGER NOT NULL, state TEXT NOT NULL DEFAULT 'active', last_hold TEXT
);
CREATE TABLE cycles(
    series INTEGER NOT NULL REFERENCES series, ordinal INTEGER NOT NULL, root INTEGER NOT NULL UNIQUE REFERENCES jobs,
    action TEXT, title TEXT, body TEXT, due INTEGER, PRIMARY KEY(series,ordinal)
);
CREATE TABLE cycle_reports(
    series INTEGER NOT NULL REFERENCES series, sequence INTEGER NOT NULL, snapshot TEXT NOT NULL CHECK(json_valid(snapshot)),
    PRIMARY KEY(series,sequence)
);
CREATE VIEW cycle_jobs AS SELECT c.series,c.ordinal,j.id,j.state,j.generation,j.delivery,
    (j.state IN ('queued','waiting','blocked') OR (j.state='running' AND r.resume_reserved=1)) AS reserved
    FROM jobs j JOIN cycles c ON c.root=coalesce(j.root,j.id)
    LEFT JOIN runs r ON r.task=j.id AND r.generation=j.generation;
CREATE VIEW cycle_budget AS SELECT s.id,s.ceiling,sum(j.generation) AS charged,
    sum(j.reserved) + EXISTS(SELECT 1 FROM cycles c WHERE c.series=s.id AND c.due IS NOT NULL) AS reserved
    FROM series s JOIN cycle_jobs j ON j.series=s.id GROUP BY s.id;
PRAGMA user_version=20;
