-- Calificaciones (spec 12b): una por cita.
CREATE TABLE calificacion (
  cita_id     uuid PRIMARY KEY REFERENCES cita (id),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  barbero_id  uuid NOT NULL,
  estrellas   smallint NOT NULL CHECK (estrellas BETWEEN 1 AND 5),
  -- Primer nombre; vacío si se anonimizó al cliente.
  nombre      text NOT NULL CHECK (char_length(nombre) <= 60),
  comentario  text NOT NULL DEFAULT '' CHECK (char_length(comentario) <= 280),
  creada_en   timestamptz NOT NULL DEFAULT now(),
  oculta_en   timestamptz,
  oculta_por  uuid REFERENCES usuario (id),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id)
);
CREATE INDEX calificacion_barbero ON calificacion (barberia_id, barbero_id, creada_en DESC);
ALTER TABLE calificacion ENABLE ROW LEVEL SECURITY;

GRANT SELECT, INSERT (cita_id, barberia_id, barbero_id, estrellas, nombre, comentario)
  ON calificacion TO parce_publico;
GRANT SELECT, UPDATE (oculta_en, oculta_por) ON calificacion TO parce_app;

CREATE POLICY publico_ver ON calificacion FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
-- Solo la cita cuyo código se presentó, atendida y con su mismo barbero.
CREATE POLICY publico_crear ON calificacion FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia()
    AND cita_id::text = current_setting('app.cita', true)
    AND EXISTS (SELECT 1 FROM cita c WHERE c.id = cita_id
      AND c.barbero_id = calificacion.barbero_id
      AND c.estado = 'completada' AND c.anonimizada_en IS NULL));
CREATE POLICY equipo_ver ON calificacion FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id));
CREATE POLICY dueno_ocultar ON calificacion FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());

CREATE FUNCTION calificacion_olvida_cliente() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  UPDATE calificacion SET nombre = '', comentario = '' WHERE cita_id = NEW.id;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_olvida_calificacion AFTER UPDATE OF anonimizada_en ON cita
  FOR EACH ROW WHEN (NEW.anonimizada_en IS NOT NULL)
  EXECUTE FUNCTION calificacion_olvida_cliente();

CREATE POLICY publico_auditar_calificacion ON auditoria FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id IS NULL AND accion = 'cita_calificada');
