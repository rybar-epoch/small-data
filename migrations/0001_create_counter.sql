-- The counter N shown on the home page ("Hello, World N!").
-- A single-row table: the CHECK constraint stops a second row being added.
CREATE TABLE counter (
    id    INTEGER PRIMARY KEY CHECK (id = 1),
    value BIGINT  NOT NULL DEFAULT 0
);

INSERT INTO counter (id, value) VALUES (1, 0);
