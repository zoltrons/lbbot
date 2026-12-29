CREATE TABLE services (
    id   serial PRIMARY KEY,
    name text NOT NULL
);

CREATE UNIQUE INDEX services_name_lower ON services (lower(name));
