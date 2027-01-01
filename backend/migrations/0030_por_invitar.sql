-- «Por invitar» (spec 18, tanda 2). Todo lo del panel es solo del dueño.
GRANT UPDATE (volver_activo) ON barberia TO parce_app;

CREATE FUNCTION por_invitar()
RETURNS TABLE (cliente_id uuid, nombre text, celular text, paga_hasta text, suspendida boolean,
               en_prueba boolean, semanas smallint, visitas int[], proxima_fin bigint,
               ultimo_envio bigint, whatsapp int[], cita_id uuid)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT cl.id, cl.nombre, cl.celular, v.paga_hasta, v.suspendida, v.en_prueba, v.semanas,
    v.visitas, v.proxima_fin, v.ultimo_envio,
    ARRAY(SELECT e.numero::int FROM envio_volver e
          WHERE e.cliente_id = cl.id AND e.canal = 'whatsapp'
            AND e.ultima = date '1970-01-01' + v.visitas[cardinality(v.visitas)]),
    (SELECT c.id FROM cita c
     WHERE c.cliente_id = cl.id AND c.barberia_id = cl.barberia_id
     ORDER BY lower(c.periodo) DESC LIMIT 1)
  FROM cliente cl CROSS JOIN LATERAL volver_de_ficha(cl.id) v
  WHERE cl.barberia_id = ctx_barberia() AND ctx_dueno() AND v.activo
  ORDER BY cl.nombre, cl.id;
$$;

CREATE FUNCTION anotar_whatsapp_volver(p_cliente uuid, p_ultima int, p_numero smallint)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  INSERT INTO envio_volver (barberia_id, cliente_id, canal, ultima, numero)
  SELECT barberia_id, id, 'whatsapp', date '1970-01-01' + p_ultima, p_numero FROM cliente
  WHERE id = p_cliente AND barberia_id = ctx_barberia() AND ctx_dueno()
  ON CONFLICT DO NOTHING;
$$;

CREATE FUNCTION apagar_volver(p_cliente uuid) RETURNS boolean
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  WITH hecho AS (
    UPDATE cliente SET volver = false, volver_por = ctx_usuario(), volver_en = now()
    WHERE id = p_cliente AND barberia_id = ctx_barberia() AND ctx_dueno()
    RETURNING 1)
  SELECT EXISTS (SELECT 1 FROM hecho);
$$;

-- Avisos del mes y cuántos reservaron en los 3 días siguientes.
CREATE FUNCTION volver_del_mes() RETURNS TABLE (avisos bigint, reservaron bigint)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT count(*), count(*) FILTER (WHERE EXISTS (
    SELECT 1 FROM cita c
    WHERE c.cliente_id = e.cliente_id AND c.barberia_id = e.barberia_id
      AND c.creada_en > e.enviado_en AND c.creada_en <= e.enviado_en + interval '3 days'))
  FROM envio_volver e JOIN barberia n ON n.id = e.barberia_id
  WHERE e.barberia_id = ctx_barberia() AND ctx_dueno()
    AND date_trunc('month', e.enviado_en AT TIME ZONE n.zona_horaria)
      = date_trunc('month', now() AT TIME ZONE n.zona_horaria);
$$;

REVOKE ALL ON FUNCTION por_invitar(), anotar_whatsapp_volver(uuid, int, smallint),
  apagar_volver(uuid), volver_del_mes() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION por_invitar(), anotar_whatsapp_volver(uuid, int, smallint),
  apagar_volver(uuid), volver_del_mes() TO parce_app;

-- Anonimizar también borra los dispositivos de sus citas.
CREATE FUNCTION cita_anonima_sin_avisos() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM suscripcion_aviso WHERE cita_id = NEW.id;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_anonima_olvida_avisos AFTER UPDATE OF anonimizada_en ON cita
  FOR EACH ROW WHEN (NEW.anonimizada_en IS NOT NULL)
  EXECUTE FUNCTION cita_anonima_sin_avisos();
