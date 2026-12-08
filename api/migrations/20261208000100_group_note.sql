-- The greeting to the couple belongs to the whole invitation, not to one guest.
ALTER TABLE invitation_group ADD COLUMN note text NOT NULL DEFAULT '';

UPDATE invitation_group g
SET note = notes.note
FROM (
    SELECT group_id, string_agg(note, E'\n' ORDER BY id) AS note
    FROM guest
    WHERE note <> ''
    GROUP BY group_id
) notes
WHERE notes.group_id = g.id;

ALTER TABLE guest DROP COLUMN note;
