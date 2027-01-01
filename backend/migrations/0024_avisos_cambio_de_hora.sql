-- Al cambiar de barbero, el anterior también se entera (spec 21, §3).
DROP FUNCTION avisos_de_equipo(uuid);

CREATE FUNCTION avisos_de_equipo(excepto uuid, tambien uuid DEFAULT NULL)
RETURNS TABLE (token text, nombre text, servicio text, fecha text, hora text, slug text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT s.token, split_part(btrim(c.nombre), ' ', 1), sv.nombre,
         to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD'),
         to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI'),
         n.slug
  FROM cita c
  JOIN barberia n ON n.id = c.barberia_id
  JOIN servicio sv ON sv.id = c.servicio_id
  JOIN suscripcion_aviso s ON s.barberia_id = c.barberia_id AND s.usuario_id IS NOT NULL
  JOIN membresia m ON m.barberia_id = c.barberia_id AND m.usuario_id = s.usuario_id
  WHERE c.barberia_id = ctx_barberia() AND c.id::text = current_setting('app.cita', true)
    AND c.anonimizada_en IS NULL
    AND s.usuario_id IS DISTINCT FROM excepto
    AND (m.rol = 'dueno' OR EXISTS (
      SELECT 1 FROM barbero b
      WHERE b.barberia_id = c.barberia_id AND b.membresia_id = m.id AND b.activo
        AND (b.id = c.barbero_id OR b.id = tambien)))
  ORDER BY s.creada_en, s.token;
$$;

REVOKE ALL ON FUNCTION avisos_de_equipo(uuid, uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION avisos_de_equipo(uuid, uuid) TO parce_publico;
