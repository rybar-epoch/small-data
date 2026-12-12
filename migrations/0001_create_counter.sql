CREATE TABLE counter (
    id    INTEGER PRIMARY KEY CHECK (id = 1),
    value BIGINT  NOT NULL DEFAULT 0
);

INSERT INTO counter (id, value) VALUES (1, 0);
