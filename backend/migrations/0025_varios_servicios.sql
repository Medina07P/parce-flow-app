-- Varios servicios en una cita (spec 21, §4). `cita.precio` y `cita.duracion_min` son los
-- totales y `cita.servicio_id` el primero.
ALTER TABLE cita ADD CONSTRAINT cita_id_barberia UNIQUE (id, barberia_id);

CREATE TABLE cita_servicio (
  barberia_id  uuid NOT NULL,
  cita_id      uuid NOT NULL,
  servicio_id  uuid NOT NULL,
  orden        smallint NOT NULL CHECK (orden BETWEEN 0 AND 3),
  precio       bigint NOT NULL CHECK (precio >= 0),
  duracion_min smallint NOT NULL CHECK (duracion_min BETWEEN 5 AND 480),
  PRIMARY KEY (cita_id, servicio_id),
  UNIQUE (cita_id, orden),
  FOREIGN KEY (cita_id, barberia_id) REFERENCES cita (id, barberia_id) ON DELETE CASCADE,
  FOREIGN KEY (servicio_id, barberia_id) REFERENCES servicio (id, barberia_id)
);

INSERT INTO cita_servicio (barberia_id, cita_id, servicio_id, orden, precio, duracion_min)
SELECT barberia_id, id, servicio_id, 0, precio, duracion_min FROM cita;

ALTER TABLE cita_servicio ENABLE ROW LEVEL SECURITY;
GRANT SELECT, INSERT, DELETE ON cita_servicio TO parce_app;
GRANT SELECT, INSERT ON cita_servicio TO parce_publico;
-- La subconsulta pasa por la política de `cita`: el barbero solo alcanza las suyas.
CREATE POLICY equipo ON cita_servicio TO parce_app
  USING (barberia_id = ctx_barberia() AND EXISTS (SELECT 1 FROM cita c WHERE c.id = cita_id))
  WITH CHECK (barberia_id = ctx_barberia() AND EXISTS (SELECT 1 FROM cita c WHERE c.id = cita_id));
CREATE POLICY publico_ver ON cita_servicio FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
-- Solo de la cita que se está creando: `creada_en` es la hora de la transacción.
CREATE POLICY publico_crear ON cita_servicio FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia()
    AND EXISTS (SELECT 1 FROM cita c WHERE c.id = cita_id AND c.creada_en = now()));

-- «Corte + Barba». Sin filas (la escribió la API anterior) queda el de la cita.
CREATE FUNCTION servicios_de_cita(p_cita uuid) RETURNS text
LANGUAGE sql STABLE SET search_path = public, pg_temp AS $$
  SELECT coalesce(
    (SELECT string_agg(s.nombre, ' + ' ORDER BY cs.orden)
     FROM cita_servicio cs JOIN servicio s ON s.id = cs.servicio_id
     WHERE cs.cita_id = p_cita),
    (SELECT s.nombre FROM cita c JOIN servicio s ON s.id = c.servicio_id WHERE c.id = p_cita));
$$;

CREATE OR REPLACE FUNCTION avisos_de_equipo(excepto uuid, tambien uuid DEFAULT NULL)
RETURNS TABLE (token text, nombre text, servicio text, fecha text, hora text, slug text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT s.token, split_part(btrim(c.nombre), ' ', 1), servicios_de_cita(c.id),
         to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'YYYY-MM-DD'),
         to_char(lower(c.periodo) AT TIME ZONE n.zona_horaria, 'HH24:MI'),
         n.slug
  FROM cita c
  JOIN barberia n ON n.id = c.barberia_id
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
