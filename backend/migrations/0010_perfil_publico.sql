-- Perfil público del barbero (spec 12a).
ALTER TABLE barbero
  ADD COLUMN identificador text,
  ADD COLUMN especialidades text[] NOT NULL DEFAULT '{}'
    CHECK (cardinality(especialidades) <= 6),
  ADD COLUMN instagram text CHECK (char_length(instagram) <= 200),
  ADD COLUMN tiktok text CHECK (char_length(tiktok) <= 200),
  ADD COLUMN youtube text CHECK (char_length(youtube) <= 200),
  ADD COLUMN facebook text CHECK (char_length(facebook) <= 200);

-- Lo que va en la dirección: minúsculas sin tildes y guiones.
CREATE FUNCTION identificador_de(nombre text) RETURNS text LANGUAGE sql IMMUTABLE
  RETURN coalesce(nullif(trim(both '-' from left(trim(both '-' from regexp_replace(
    translate(lower(nombre), 'áàäâãéèëêíìïîóòöôõúùüûñç', 'aaaaaeeeeiiiiooooouuuunc'),
    '[^a-z0-9]+', '-', 'g')), 40)), ''), 'barbero');

CREATE FUNCTION identificador_libre(barberia uuid, nombre text) RETURNS text
LANGUAGE plpgsql AS $$
DECLARE
  base text := identificador_de(nombre);
  candidato text := base;
  n int := 1;
BEGIN
  -- Dos altas a la vez del mismo nombre esperan turno.
  PERFORM pg_advisory_xact_lock(hashtextextended(barberia::text, 12));
  WHILE EXISTS (SELECT 1 FROM barbero b
                WHERE b.barberia_id = barberia AND b.identificador = candidato) LOOP
    n := n + 1;
    candidato := base || '-' || n;
  END LOOP;
  RETURN candidato;
END $$;

DO $$
DECLARE f record;
BEGIN
  FOR f IN SELECT id, barberia_id, nombre FROM barbero ORDER BY creado_en, id LOOP
    UPDATE barbero SET identificador = identificador_libre(f.barberia_id, f.nombre)
    WHERE id = f.id;
  END LOOP;
END $$;

ALTER TABLE barbero
  ALTER COLUMN identificador SET NOT NULL,
  ADD UNIQUE (barberia_id, identificador);

CREATE FUNCTION poner_identificador() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  NEW.identificador := identificador_libre(NEW.barberia_id, NEW.nombre);
  RETURN NEW;
END $$;

CREATE TRIGGER barbero_identificador BEFORE INSERT ON barbero
  FOR EACH ROW EXECUTE FUNCTION poner_identificador();

GRANT SELECT (identificador, especialidades, instagram, tiktok, youtube, facebook)
  ON barbero TO parce_publico;
