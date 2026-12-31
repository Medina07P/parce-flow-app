-- Avisos push (spec 12c). La tanda 2 añade los del equipo.
CREATE TABLE suscripcion_aviso (
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  cita_id     uuid NOT NULL REFERENCES cita (id),
  token       text NOT NULL CHECK (char_length(token) <= 4096),
  -- Inicio (segundos UTC) de la cita ya recordada a este dispositivo.
  recordado_de bigint,
  creada_en   timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (cita_id, token)
);
CREATE INDEX suscripcion_aviso_barberia ON suscripcion_aviso (barberia_id);
ALTER TABLE suscripcion_aviso ENABLE ROW LEVEL SECURITY;

GRANT SELECT, DELETE, INSERT (barberia_id, cita_id, token), UPDATE (recordado_de)
  ON suscripcion_aviso TO parce_publico;

-- Solo la cita cuyo código se presentó.
CREATE POLICY publico_cita ON suscripcion_aviso TO parce_publico
  USING (barberia_id = ctx_barberia() AND cita_id::text = current_setting('app.cita', true))
  WITH CHECK (barberia_id = ctx_barberia() AND cita_id::text = current_setting('app.cita', true)
    AND EXISTS (SELECT 1 FROM cita c WHERE c.id = cita_id AND c.barberia_id = ctx_barberia()));

CREATE FUNCTION limpiar_avisos_pasados() RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM suscripcion_aviso s USING cita c
  WHERE c.id = s.cita_id AND s.barberia_id = ctx_barberia() AND upper(c.periodo) < now();
$$;
REVOKE ALL ON FUNCTION limpiar_avisos_pasados() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION limpiar_avisos_pasados() TO parce_publico;

CREATE FUNCTION avisos_olvidan_cliente() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM suscripcion_aviso WHERE cita_id = NEW.id;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_olvida_avisos AFTER UPDATE OF anonimizada_en ON cita
  FOR EACH ROW WHEN (NEW.anonimizada_en IS NOT NULL)
  EXECUTE FUNCTION avisos_olvidan_cliente();
