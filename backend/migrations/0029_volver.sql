-- Recordatorios para volver (spec 18, tanda 1).
ALTER TABLE barberia ADD COLUMN volver_activo boolean NOT NULL DEFAULT true;

ALTER TABLE cliente
  ADD COLUMN volver boolean NOT NULL DEFAULT false,
  ADD COLUMN volver_semanas smallint CHECK (volver_semanas BETWEEN 1 AND 8),
  -- Vacío, lo cambió el propio cliente.
  ADD COLUMN volver_por uuid REFERENCES usuario (id),
  ADD COLUMN volver_en timestamptz,
  ADD COLUMN volver_programado bigint;

ALTER TABLE suscripcion_aviso ADD COLUMN volver boolean NOT NULL DEFAULT false;
GRANT INSERT (volver), UPDATE (volver) ON suscripcion_aviso TO parce_publico;

CREATE TABLE envio_volver (
  barberia_id uuid NOT NULL,
  cliente_id  uuid NOT NULL,
  canal       text NOT NULL CHECK (canal IN ('push', 'whatsapp')),
  -- La última visita del ciclo.
  ultima      date NOT NULL,
  numero      smallint NOT NULL CHECK (numero IN (1, 2)),
  enviado_en  timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (cliente_id, canal, ultima, numero),
  FOREIGN KEY (cliente_id, barberia_id) REFERENCES cliente (id, barberia_id) ON DELETE CASCADE
);
-- Sin permisos para nadie: solo las funciones de abajo.
ALTER TABLE envio_volver ENABLE ROW LEVEL SECURITY;

CREATE OR REPLACE FUNCTION limpiar_avisos_pasados() RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM suscripcion_aviso s USING cita c
  WHERE c.id = s.cita_id AND s.barberia_id = ctx_barberia()
    AND upper(c.periodo) < now() - CASE WHEN s.premios OR s.volver THEN interval '1 year'
                                        ELSE interval '0' END;
$$;

CREATE FUNCTION ficha_de_cita(p_cita uuid) RETURNS uuid
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT cliente_id FROM cita
  WHERE id = p_cita AND barberia_id = ctx_barberia() AND anonimizada_en IS NULL;
$$;

CREATE FUNCTION volver_ofrecido() RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT coalesce((SELECT volver_activo FROM barberia WHERE id = ctx_barberia()), false);
$$;

CREATE FUNCTION volver_de_cita(p_cita uuid)
RETURNS TABLE (ofrece boolean, activo boolean, semanas smallint)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT volver_ofrecido(), cl.volver, cl.volver_semanas
  FROM cliente cl
  WHERE cl.id = ficha_de_cita(p_cita) AND cl.barberia_id = ctx_barberia();
$$;

CREATE FUNCTION guardar_volver(p_cita uuid, p_si boolean, p_semanas smallint) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cliente SET volver = p_si, volver_semanas = p_semanas, volver_por = NULL,
    volver_en = now()
  WHERE id = ficha_de_cita(p_cita) AND barberia_id = ctx_barberia();
$$;

-- La casilla al reservar: solo enciende.
CREATE FUNCTION anotar_volver(p_cita uuid) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cliente SET volver = true, volver_por = NULL, volver_en = now()
  WHERE id = ficha_de_cita(p_cita) AND barberia_id = ctx_barberia() AND NOT volver;
$$;

CREATE FUNCTION volver_de_ficha(p_cliente uuid)
RETURNS TABLE (activo boolean, barberia text, slug text, zona text, paga_hasta text,
               suspendida boolean, en_prueba boolean, semanas smallint, visitas int[],
               proxima_fin bigint, programado bigint, enviados int[], ultimo_envio bigint)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  WITH v AS (
    SELECT (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date AS dia
    FROM cita c JOIN barberia n ON n.id = c.barberia_id
    WHERE c.cliente_id = p_cliente AND c.barberia_id = ctx_barberia()
      AND c.estado NOT IN ('cancelada', 'no_asistio') AND upper(c.periodo) <= now()
      AND c.anonimizada_en IS NULL
  )
  SELECT cl.volver AND n.volver_activo, n.nombre, n.slug, n.zona_horaria,
    to_char(n.paga_hasta, 'YYYY-MM-DD'), n.suspendida_en IS NOT NULL, n.en_prueba,
    cl.volver_semanas,
    ARRAY(SELECT dia - date '1970-01-01' FROM v ORDER BY dia),
    (SELECT extract(epoch FROM upper(c.periodo))::bigint FROM cita c
     WHERE c.cliente_id = cl.id AND c.barberia_id = cl.barberia_id
       AND c.estado IN ('reservada', 'confirmada') AND upper(c.periodo) > now()
     ORDER BY lower(c.periodo) LIMIT 1),
    cl.volver_programado,
    ARRAY(SELECT e.numero::int FROM envio_volver e
          WHERE e.cliente_id = cl.id AND e.ultima = (SELECT max(dia) FROM v)),
    (SELECT extract(epoch FROM max(e.enviado_en))::bigint FROM envio_volver e
     WHERE e.cliente_id = cl.id)
  FROM cliente cl JOIN barberia n ON n.id = cl.barberia_id
  WHERE cl.id = p_cliente AND cl.barberia_id = ctx_barberia();
$$;

CREATE FUNCTION programar_volver(p_cliente uuid, p_cuando bigint) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cliente SET volver_programado = p_cuando
  WHERE id = p_cliente AND barberia_id = ctx_barberia();
$$;

-- Un dispositivo una vez, con su cita más reciente.
CREATE FUNCTION destinos_de_volver(p_cliente uuid)
RETURNS TABLE (token text, cita_id uuid, barbero text, servicios uuid[])
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT DISTINCT ON (a.token) a.token, c.id, b.identificador,
    ARRAY(SELECT s.servicio_id FROM cita_servicio s WHERE s.cita_id = c.id ORDER BY s.orden)
  FROM cita c
  JOIN barbero b ON b.id = c.barbero_id
  JOIN suscripcion_aviso a ON a.cita_id = c.id AND a.volver
  WHERE c.cliente_id = p_cliente AND c.barberia_id = ctx_barberia()
    AND c.anonimizada_en IS NULL
  ORDER BY a.token, lower(c.periodo) DESC;
$$;

CREATE FUNCTION anotar_envio_volver(p_cliente uuid, p_ultima int, p_numero smallint)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  INSERT INTO envio_volver (barberia_id, cliente_id, canal, ultima, numero)
  SELECT barberia_id, id, 'push', date '1970-01-01' + p_ultima, p_numero FROM cliente
  WHERE id = p_cliente AND barberia_id = ctx_barberia()
  ON CONFLICT DO NOTHING;
$$;

REVOKE ALL ON FUNCTION ficha_de_cita(uuid), volver_ofrecido(), volver_de_cita(uuid),
  guardar_volver(uuid, boolean, smallint), anotar_volver(uuid), volver_de_ficha(uuid),
  programar_volver(uuid, bigint), destinos_de_volver(uuid),
  anotar_envio_volver(uuid, int, smallint) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION ficha_de_cita(uuid), volver_ofrecido(), volver_de_cita(uuid),
  guardar_volver(uuid, boolean, smallint), anotar_volver(uuid), volver_de_ficha(uuid),
  programar_volver(uuid, bigint), destinos_de_volver(uuid),
  anotar_envio_volver(uuid, int, smallint) TO parce_publico;
