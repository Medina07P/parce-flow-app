-- El enlace de la cita (spec 07f): el cliente confirma que asiste o cancela sin cuenta.
ALTER TABLE cita
  ADD COLUMN asistencia_en timestamptz,
  ADD COLUMN movida boolean NOT NULL DEFAULT false;

ALTER TABLE cita DROP CONSTRAINT cita_cancelada_por_check,
  ADD CONSTRAINT cita_cancelada_por_check
    CHECK (cancelada_por IN ('dueno', 'barbero', 'cliente'));

-- Si cambia la hora o se cancela, lo que el cliente confirmó ya no vale.
CREATE FUNCTION cita_olvida_asistencia() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF lower(NEW.periodo) <> lower(OLD.periodo) THEN
    NEW.movida := true;
    NEW.asistencia_en := NULL;
  END IF;
  IF NEW.estado = 'cancelada' THEN
    NEW.asistencia_en := NULL;
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_asistencia BEFORE UPDATE OF periodo, estado ON cita
  FOR EACH ROW EXECUTE FUNCTION cita_olvida_asistencia();

GRANT SELECT (nombre, cancelada_por, asistencia_en, movida),
      UPDATE (estado, cancelada_por, asistencia_en) ON cita TO parce_publico;
GRANT SELECT (plazo_cancelacion_h) ON barberia TO parce_publico;

-- Solo la cita cuyo código se presentó, aunque la API se equivoque.
CREATE POLICY publico_cambiar ON cita FOR UPDATE TO parce_publico
  USING (barberia_id = ctx_barberia() AND id::text = current_setting('app.cita', true)
    AND estado IN ('reservada', 'confirmada'))
  WITH CHECK (barberia_id = ctx_barberia() AND id::text = current_setting('app.cita', true)
    AND (estado IN ('reservada', 'confirmada')
      OR (estado = 'cancelada' AND cancelada_por = 'cliente')));

CREATE POLICY publico_auditar_enlace ON auditoria FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id IS NULL
    AND accion IN ('cita_cancelada', 'asistencia_confirmada'));
