-- When the group arrives in and leaves Kraków, in local time.
ALTER TABLE invitation_group
    ADD COLUMN arrival   timestamp,
    ADD COLUMN departure timestamp,
    ADD CHECK (departure >= arrival);
