-- Registro propio, prueba y «Pedir premium» (spec 20).
ALTER TABLE barberia
  ADD COLUMN en_prueba boolean NOT NULL DEFAULT false,
  ADD COLUMN pidio_premium_en timestamptz,
  ADD COLUMN celular_contacto text CHECK (celular_contacto ~ '^3[0-9]{9}$');
CREATE UNIQUE INDEX barberia_celular_contacto ON barberia (celular_contacto)
  WHERE celular_contacto IS NOT NULL;
GRANT SELECT (en_prueba) ON barberia TO parce_publico;
GRANT UPDATE (en_prueba, pidio_premium_en) ON barberia TO parce_app;

-- Prueba de quién aceptó qué versión. Solo la escribe la función de registro.
CREATE TABLE aceptacion (
  id          bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  usuario_id  uuid NOT NULL REFERENCES usuario (id),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  version     text NOT NULL,
  creada_en   timestamptz NOT NULL DEFAULT now()
);
ALTER TABLE aceptacion ENABLE ROW LEVEL SECURITY;
CREATE POLICY admin_ve ON aceptacion FOR SELECT USING (ctx_superadmin());
GRANT SELECT ON aceptacion TO parce_app;

CREATE FUNCTION enlace_libre(p_slug text) RETURNS boolean
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT NOT EXISTS (SELECT 1 FROM barberia WHERE slug = p_slug)
$$;

-- Quien se registra aún no tiene usuario ni membresía: el correo verificado llega en el
-- contexto. Si no devuelve «creada», quien llama deshace la transacción.
CREATE FUNCTION registrar_barberia(
  p_uid text, p_persona text, p_slug text, p_nombre text, p_celular text,
  p_barbero text, p_version text, p_hasta date
) RETURNS TABLE (resultado text, barberia uuid)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE
  v_correo text := ctx_correo();
  v_usuario uuid;
  v_barberia uuid;
  v_sede uuid;
  v_membresia uuid;
  v_regla text;
BEGIN
  IF v_correo IS NULL THEN
    RAISE EXCEPTION 'sin correo en el contexto';
  END IF;
  INSERT INTO usuario AS u (correo, firebase_uid, nombre) VALUES (v_correo, p_uid, p_persona)
    ON CONFLICT (correo) DO UPDATE SET firebase_uid = EXCLUDED.firebase_uid
    RETURNING u.id INTO v_usuario;
  IF EXISTS (SELECT 1 FROM membresia m WHERE m.correo = v_correo)
     OR EXISTS (SELECT 1 FROM aceptacion a WHERE a.usuario_id = v_usuario) THEN
    RETURN QUERY SELECT 'prueba_usada'::text, NULL::uuid;
    RETURN;
  END IF;
  BEGIN
    INSERT INTO barberia AS b
      (slug, nombre, zona_horaria, moneda, paga_hasta, en_prueba, celular_contacto)
    VALUES (p_slug, p_nombre, 'America/Bogota', 'COP', p_hasta, true, p_celular)
    RETURNING b.id INTO v_barberia;
  EXCEPTION WHEN unique_violation THEN
    GET STACKED DIAGNOSTICS v_regla = CONSTRAINT_NAME;
    RETURN QUERY SELECT
      CASE WHEN v_regla = 'barberia_celular_contacto' THEN 'prueba_usada'
           ELSE 'enlace_ocupado' END, NULL::uuid;
    RETURN;
  END;
  INSERT INTO sede AS s (barberia_id, nombre) VALUES (v_barberia, 'Principal')
    RETURNING s.id INTO v_sede;
  INSERT INTO membresia AS m (barberia_id, correo, usuario_id, rol)
    VALUES (v_barberia, v_correo, v_usuario, 'dueno') RETURNING m.id INTO v_membresia;
  IF p_barbero IS NOT NULL THEN
    INSERT INTO barbero (barberia_id, sede_id, membresia_id, nombre, color)
      VALUES (v_barberia, v_sede, v_membresia, p_barbero, 0);
  END IF;
  INSERT INTO aceptacion (usuario_id, barberia_id, version)
    VALUES (v_usuario, v_barberia, p_version);
  INSERT INTO auditoria (barberia_id, usuario_id, accion)
    VALUES (v_barberia, v_usuario, 'barberia_registrada');
  RETURN QUERY SELECT 'creada'::text, v_barberia;
END $$;

-- `false` si no es el dueño o ya la pidió en el último día.
CREATE FUNCTION pedir_premium(p_barberia uuid) RETURNS boolean
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  UPDATE barberia b SET pidio_premium_en = now()
  WHERE b.id = p_barberia
    AND EXISTS (SELECT 1 FROM membresia m WHERE m.barberia_id = b.id
                AND m.usuario_id = ctx_usuario() AND m.rol = 'dueno')
    AND (b.pidio_premium_en IS NULL OR b.pidio_premium_en < now() - interval '1 day');
  RETURN FOUND;
END $$;

REVOKE ALL ON FUNCTION enlace_libre(text), pedir_premium(uuid),
  registrar_barberia(text, text, text, text, text, text, text, date) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION enlace_libre(text), pedir_premium(uuid),
  registrar_barberia(text, text, text, text, text, text, text, date) TO parce_app;
