-- Cuenta del cliente (spec 16). Solo la usa el rol público, con el uid de la sesión.
CREATE FUNCTION ctx_uid() RETURNS text LANGUAGE sql STABLE
  RETURN nullif(current_setting('app.firebase_uid', true), '');

CREATE TABLE cuenta_cliente (
  id               uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  firebase_uid     text NOT NULL UNIQUE CHECK (char_length(firebase_uid) <= 128),
  nombre           text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  celular          text CHECK (char_length(celular) <= 20),
  politica_version text NOT NULL,
  aceptada_en      timestamptz NOT NULL DEFAULT now(),
  creada_en        timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE cuenta_cita (
  cita_id     uuid PRIMARY KEY REFERENCES cita (id) ON DELETE CASCADE,
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  cuenta_id   uuid NOT NULL REFERENCES cuenta_cliente (id) ON DELETE CASCADE,
  creada_en   timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX cuenta_cita_cuenta ON cuenta_cita (cuenta_id);

ALTER TABLE cuenta_cliente ENABLE ROW LEVEL SECURITY;
ALTER TABLE cuenta_cita ENABLE ROW LEVEL SECURITY;

GRANT SELECT, DELETE, INSERT (firebase_uid, nombre, celular, politica_version),
  UPDATE (nombre, celular, politica_version, aceptada_en)
  ON cuenta_cliente TO parce_publico;
GRANT SELECT, DELETE, INSERT (cita_id, barberia_id, cuenta_id) ON cuenta_cita TO parce_publico;

CREATE POLICY propia ON cuenta_cliente TO parce_publico
  USING (firebase_uid = ctx_uid()) WITH CHECK (firebase_uid = ctx_uid());

CREATE POLICY propia ON cuenta_cita TO parce_publico
  USING (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid()))
  WITH CHECK (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid())
    AND barberia_id = ctx_barberia()
    AND cita_id::text = current_setting('app.cita', true)
    AND EXISTS (SELECT 1 FROM cita c WHERE c.id = cita_id
      AND c.barberia_id = ctx_barberia() AND c.anonimizada_en IS NULL));

CREATE FUNCTION cuentas_olvidan_cliente() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM cuenta_cita WHERE cita_id = NEW.id;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_olvida_cuenta AFTER UPDATE OF anonimizada_en ON cita
  FOR EACH ROW WHEN (NEW.anonimizada_en IS NOT NULL)
  EXECUTE FUNCTION cuentas_olvidan_cliente();
