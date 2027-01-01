-- Cuántas veces ha faltado un cliente (spec 21, §2). El barbero no ve las citas de otros,
-- así que el total de la barbería sale de aquí, y solo como número.
CREATE FUNCTION faltas_de(p_cliente uuid) RETURNS integer
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT count(*)::int FROM cita
  WHERE barberia_id = ctx_barberia() AND cliente_id = p_cliente AND estado = 'no_asistio';
$$;

CREATE FUNCTION faltas_de_celular(p_celular text) RETURNS integer
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT count(*)::int FROM cita c
  JOIN cliente cl ON cl.id = c.cliente_id AND cl.barberia_id = c.barberia_id
  WHERE c.barberia_id = ctx_barberia() AND cl.celular = p_celular AND c.estado = 'no_asistio';
$$;

REVOKE ALL ON FUNCTION faltas_de(uuid), faltas_de_celular(text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION faltas_de(uuid), faltas_de_celular(text) TO parce_app;
