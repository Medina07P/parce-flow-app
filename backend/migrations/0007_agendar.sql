-- El dueño le activa a un barbero agendar y mover sus propias citas (spec 07d, tanda 2).
ALTER TABLE membresia ADD COLUMN puede_agendar boolean NOT NULL DEFAULT false;
GRANT UPDATE (puede_agendar) ON membresia TO parce_app;
