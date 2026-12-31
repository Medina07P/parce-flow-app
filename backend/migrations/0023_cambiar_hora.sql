-- El cliente cambia la hora desde su enlace (spec 21, §3).
GRANT UPDATE (barbero_id, periodo) ON cita TO parce_publico;

-- «Movida» dice que la cambió el equipo: si la cambia el cliente, no.
CREATE OR REPLACE FUNCTION cita_olvida_asistencia() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
  IF lower(NEW.periodo) <> lower(OLD.periodo) THEN
    NEW.movida := current_user <> 'parce_publico';
    NEW.asistencia_en := NULL;
  END IF;
  IF NEW.estado = 'cancelada' THEN
    NEW.asistencia_en := NULL;
  END IF;
  RETURN NEW;
END $$;

DROP POLICY publico_auditar_enlace ON auditoria;
CREATE POLICY publico_auditar_enlace ON auditoria FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id IS NULL
    AND accion IN ('cita_cancelada', 'asistencia_confirmada', 'cita_hora_cambiada'));
