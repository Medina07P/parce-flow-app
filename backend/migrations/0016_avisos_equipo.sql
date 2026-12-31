-- Avisos al equipo (spec 12c §3).
ALTER TABLE suscripcion_aviso DROP CONSTRAINT suscripcion_aviso_pkey;
ALTER TABLE suscripcion_aviso
  ALTER COLUMN cita_id DROP NOT NULL,
  ADD COLUMN usuario_id uuid REFERENCES usuario (id),
  ADD CONSTRAINT suscripcion_aviso_de CHECK ((cita_id IS NULL) <> (usuario_id IS NULL)),
  ADD CONSTRAINT suscripcion_aviso_cita UNIQUE (cita_id, token),
  ADD CONSTRAINT suscripcion_aviso_usuario UNIQUE (barberia_id, usuario_id, token);

GRANT SELECT, DELETE, INSERT (barberia_id, usuario_id, token) ON suscripcion_aviso TO parce_app;

-- Cada quien, solo sus dispositivos.
CREATE POLICY miembro_propio ON suscripcion_aviso TO parce_app
  USING (barberia_id = ctx_barberia() AND usuario_id = ctx_usuario())
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id = ctx_usuario()
    AND EXISTS (SELECT 1 FROM membresia m
                WHERE m.barberia_id = ctx_barberia() AND m.usuario_id = ctx_usuario()));

-- Quién se entera de la cita fijada en el contexto. Corre como dueño de las tablas porque
-- quien reserva no puede leer las suscripciones ni las membresías.
CREATE FUNCTION avisos_de_equipo(excepto uuid)
RETURNS TABLE (token text, nombre text, servicio text, fecha text, hora text, slug text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT s.token, split_part(btrim(c.nombre), ' ', 1), sv.nombre,
         to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD'),
         to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI'),
         n.slug
  FROM cita c
  JOIN barberia n ON n.id = c.barberia_id
  JOIN barbero b ON b.id = c.barbero_id
  JOIN servicio sv ON sv.id = c.servicio_id
  JOIN suscripcion_aviso s ON s.barberia_id = c.barberia_id AND s.usuario_id IS NOT NULL
  JOIN membresia m ON m.barberia_id = c.barberia_id AND m.usuario_id = s.usuario_id
  WHERE c.barberia_id = ctx_barberia() AND c.id::text = current_setting('app.cita', true)
    AND c.anonimizada_en IS NULL
    AND s.usuario_id IS DISTINCT FROM excepto
    AND (m.rol = 'dueno' OR (m.id = b.membresia_id AND b.activo))
  ORDER BY s.creada_en, s.token;
$$;

CREATE FUNCTION olvidar_aviso_de_equipo(p_token text) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM suscripcion_aviso
  WHERE barberia_id = ctx_barberia() AND usuario_id IS NOT NULL AND token = p_token;
$$;

REVOKE ALL ON FUNCTION avisos_de_equipo(uuid), olvidar_aviso_de_equipo(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION avisos_de_equipo(uuid), olvidar_aviso_de_equipo(text) TO parce_publico;

-- A quien se retira de la barbería no le llega nada más.
CREATE FUNCTION avisos_olvidan_miembro() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM suscripcion_aviso
  WHERE barberia_id = OLD.barberia_id AND usuario_id = OLD.usuario_id;
  RETURN OLD;
END $$;
CREATE TRIGGER membresia_olvida_avisos AFTER DELETE ON membresia
  FOR EACH ROW EXECUTE FUNCTION avisos_olvidan_miembro();
