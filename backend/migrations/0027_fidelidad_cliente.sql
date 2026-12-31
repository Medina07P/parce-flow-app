-- Fidelidad, lo que ve el cliente y el aviso de premio (spec 17, tanda 2).
ALTER TABLE suscripcion_aviso ADD COLUMN premios boolean NOT NULL DEFAULT false;
GRANT INSERT (premios), UPDATE (premios) ON suscripcion_aviso TO parce_publico;

ALTER TABLE premio ADD COLUMN avisado_en timestamptz;

-- Quien pidió avisos de premios se conserva un año; los demás, hasta que pasa la cita.
CREATE OR REPLACE FUNCTION limpiar_avisos_pasados() RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM suscripcion_aviso s USING cita c
  WHERE c.id = s.cita_id AND s.barberia_id = ctx_barberia()
    AND upper(c.periodo) < now() - CASE WHEN s.premios THEN interval '1 year'
                                        ELSE interval '0' END;
$$;

GRANT SELECT (barberia_id, activo, cortes, descuento) ON programa_fidelidad TO parce_publico;
CREATE POLICY publico_ver ON programa_fidelidad FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());

CREATE FUNCTION fidelidad_publica()
RETURNS TABLE (activo boolean, sellos int, cortes smallint, premio smallint)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT v.activo, v.sellos, v.cortes, v.premio
  FROM cita c
  LEFT JOIN programa_fidelidad f ON f.barberia_id = c.barberia_id
  CROSS JOIN LATERAL (SELECT tarjeta_vencida(c.cliente_id, now(), NULL) AS vencida) t
  CROSS JOIN LATERAL (SELECT
    coalesce(f.activo, false) AS activo,
    CASE WHEN t.vencida THEN 0 ELSE (SELECT count(*)::int FROM sello s
      WHERE s.cliente_id = c.cliente_id AND s.premio_id IS NULL) END AS sellos,
    coalesce(f.cortes, 6::smallint) AS cortes,
    CASE WHEN t.vencida THEN NULL ELSE (SELECT p.descuento FROM premio p
      WHERE p.cliente_id = c.cliente_id AND p.cita_id IS NULL
      ORDER BY p.creado_en, p.id LIMIT 1) END AS premio) v
  WHERE c.id::text = current_setting('app.cita', true) AND c.barberia_id = ctx_barberia()
    AND c.estado = 'completada' AND c.cliente_id IS NOT NULL AND c.anonimizada_en IS NULL
    AND (v.activo OR v.premio IS NOT NULL);
$$;

CREATE FUNCTION premio_de_cita_por_avisar(p_cita uuid)
RETURNS uuid LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT p.id FROM sello s JOIN premio p ON p.id = s.premio_id
  WHERE s.cita_id = p_cita AND s.barberia_id = ctx_barberia()
    AND p.cita_id IS NULL AND p.avisado_en IS NULL;
$$;

CREATE FUNCTION avisos_de_premio(p_premio uuid)
RETURNS TABLE (barberia text, token text, cita_id uuid)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT DISTINCT ON (a.token) n.nombre, a.token, c.id
  FROM premio p
  JOIN barberia n ON n.id = p.barberia_id
  JOIN cita c ON c.cliente_id = p.cliente_id AND c.anonimizada_en IS NULL
  JOIN suscripcion_aviso a ON a.cita_id = c.id AND a.premios
  WHERE p.id = p_premio AND p.barberia_id = ctx_barberia()
    AND p.cita_id IS NULL AND p.avisado_en IS NULL
    AND NOT tarjeta_vencida(p.cliente_id, now(), NULL)
  ORDER BY a.token, lower(c.periodo) DESC;
$$;

CREATE FUNCTION premio_avisado(p_premio uuid)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE premio SET avisado_en = now() WHERE id = p_premio AND barberia_id = ctx_barberia();
$$;

-- El equipo necesita saber si esta cita completó la tarjeta.
DROP FUNCTION fidelidad_de_cita(uuid);
CREATE FUNCTION fidelidad_de_cita(p_cita uuid)
RETURNS TABLE (activo boolean, sellos int, cortes smallint, premio smallint,
               aplicado smallint, valor bigint, participa boolean, ganado smallint)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT coalesce(f.activo, false) AND c.cliente_id IS NOT NULL,
    CASE WHEN v.vencida THEN 0 ELSE (SELECT count(*)::int FROM sello s
      WHERE s.cliente_id = c.cliente_id AND s.premio_id IS NULL) END,
    coalesce(f.cortes, 6::smallint),
    CASE WHEN v.vencida OR c.estado IN ('cancelada', 'no_asistio') THEN NULL ELSE (
      SELECT pr.descuento FROM premio pr
      WHERE pr.cliente_id = c.cliente_id AND pr.cita_id IS NULL
        AND NOT EXISTS (SELECT 1 FROM sello x WHERE x.premio_id = pr.id AND x.cita_id = c.id)
      ORDER BY pr.creado_en, pr.id LIMIT 1) END,
    u.descuento, u.valor,
    EXISTS (SELECT 1 FROM cita_servicio cs JOIN fidelidad_servicio fs
              ON fs.barberia_id = cs.barberia_id AND fs.servicio_id = cs.servicio_id
            WHERE cs.cita_id = c.id),
    (SELECT pr.descuento FROM sello s JOIN premio pr ON pr.id = s.premio_id
     WHERE s.cita_id = c.id AND pr.cita_id IS NULL)
  FROM cita c
  CROSS JOIN LATERAL (SELECT tarjeta_vencida(c.cliente_id, now(), c.id) AS vencida) v
  LEFT JOIN programa_fidelidad f ON f.barberia_id = c.barberia_id
  LEFT JOIN premio u ON u.cita_id = c.id
  WHERE c.id = p_cita AND c.barberia_id = ctx_barberia() AND ctx_atiende(c.barbero_id);
$$;

REVOKE ALL ON FUNCTION fidelidad_publica(), premio_de_cita_por_avisar(uuid),
  avisos_de_premio(uuid), premio_avisado(uuid), fidelidad_de_cita(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION fidelidad_publica(), premio_de_cita_por_avisar(uuid),
  avisos_de_premio(uuid), premio_avisado(uuid) TO parce_publico;
GRANT EXECUTE ON FUNCTION fidelidad_de_cita(uuid) TO parce_app;
