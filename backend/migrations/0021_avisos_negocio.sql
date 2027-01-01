-- Avisos de negocio y embudo (spec 20 §6 y §11).
CREATE TABLE aviso_admin (
  usuario_id uuid NOT NULL REFERENCES usuario (id),
  token      text NOT NULL CHECK (char_length(token) <= 4096),
  creada_en  timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (usuario_id, token)
);
ALTER TABLE aviso_admin ENABLE ROW LEVEL SECURITY;
CREATE POLICY propio ON aviso_admin TO parce_app
  USING (ctx_superadmin() AND usuario_id = ctx_usuario())
  WITH CHECK (ctx_superadmin() AND usuario_id = ctx_usuario());
GRANT SELECT, INSERT, DELETE ON aviso_admin TO parce_app;

-- Lo pide el servidor al crearse una barbería o pedir premium: quien actúa no es superadmin.
CREATE FUNCTION avisos_de_admin(p_barberia uuid) RETURNS TABLE (token text, nombre text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT a.token, b.nombre
  FROM aviso_admin a
  JOIN usuario u ON u.id = a.usuario_id AND u.es_superadmin
  JOIN barberia b ON b.id = p_barberia
  ORDER BY a.creada_en, a.token;
$$;

CREATE FUNCTION olvidar_aviso_de_admin(p_token text) RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM aviso_admin WHERE token = p_token;
$$;

-- La tarea del penúltimo día: si ya pagó, cambió la fecha o está suspendida, no devuelve nada.
CREATE FUNCTION avisos_fin_de_prueba(p_hasta date)
RETURNS TABLE (token text, slug text, nombre text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT s.token, b.slug, b.nombre
  FROM barberia b
  JOIN membresia m ON m.barberia_id = b.id AND m.rol = 'dueno'
  JOIN suscripcion_aviso s ON s.barberia_id = b.id AND s.usuario_id = m.usuario_id
  WHERE b.id = ctx_barberia() AND b.en_prueba AND b.paga_hasta = p_hasta
    AND b.suspendida_en IS NULL
  ORDER BY s.creada_en, s.token;
$$;

CREATE FUNCTION embudo()
RETURNS TABLE (barberia_id uuid, lista boolean, con_reserva boolean, con_pago boolean,
               pidio boolean, celular text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT b.id,
    EXISTS (SELECT 1 FROM servicio s WHERE s.barberia_id = b.id AND s.activo)
      AND EXISTS (SELECT 1 FROM barbero p JOIN jornada j ON j.barbero_id = p.id
                  WHERE p.barberia_id = b.id AND p.activo),
    EXISTS (SELECT 1 FROM cita c WHERE c.barberia_id = b.id),
    EXISTS (SELECT 1 FROM pago g WHERE g.barberia_id = b.id),
    b.pidio_premium_en IS NOT NULL,
    b.celular_contacto
  FROM barberia b
  WHERE ctx_superadmin();
$$;

REVOKE ALL ON FUNCTION avisos_de_admin(uuid), olvidar_aviso_de_admin(text),
  avisos_fin_de_prueba(date), embudo() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION avisos_de_admin(uuid), olvidar_aviso_de_admin(text), embudo()
  TO parce_app;
GRANT EXECUTE ON FUNCTION avisos_fin_de_prueba(date) TO parce_publico;
