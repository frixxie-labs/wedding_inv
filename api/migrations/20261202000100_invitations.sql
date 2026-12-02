CREATE TYPE attendance AS ENUM ('pending', 'attending', 'declined');

-- Event details (venue, timeline, prose) live in version-controlled web
-- content; the database only holds what the backend enforces.
CREATE TABLE event (
    id            text PRIMARY KEY CHECK (id ~ '^[a-z0-9-]+$'),
    starts_on     date NOT NULL,
    rsvp_deadline timestamptz
);

CREATE TABLE invitation_group (
    id            bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    label         text NOT NULL UNIQUE CHECK (btrim(label) <> ''),
    token_digest  bytea NOT NULL UNIQUE CHECK (octet_length(token_digest) = 32),
    revoked_at    timestamptz,
    rsvp_reopened boolean NOT NULL DEFAULT false,
    created_at    timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE guest (
    id       bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    group_id bigint NOT NULL REFERENCES invitation_group (id) ON DELETE CASCADE,
    name     text NOT NULL CHECK (btrim(name) <> ''),
    dietary  text NOT NULL DEFAULT '',
    note     text NOT NULL DEFAULT '',
    UNIQUE (group_id, name)
);

-- A row means the guest is invited to the event. No row means not invited,
-- which is different from a pending response.
CREATE TABLE event_invitation (
    guest_id     bigint NOT NULL REFERENCES guest (id) ON DELETE CASCADE,
    event_id     text NOT NULL REFERENCES event (id),
    attendance   attendance NOT NULL DEFAULT 'pending',
    responded_at timestamptz,
    PRIMARY KEY (guest_id, event_id),
    CHECK ((attendance = 'pending') = (responded_at IS NULL))
);

CREATE INDEX event_invitation_event_idx ON event_invitation (event_id, attendance);

INSERT INTO event (id, starts_on) VALUES
    ('day1', '2027-06-11'),
    ('day2', '2027-06-12');
