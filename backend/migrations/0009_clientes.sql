-- Clientes (spec 08a): nota de gustos y anonimización.
ALTER TABLE cliente
  ADD COLUMN nota text NOT NULL DEFAULT '' CHECK (char_length(nota) <= 300),
  -- El nombre del barbero que la cambió; vacío si fue el dueño. Se guarda aquí porque
  -- un barbero no puede leer las membresías de los demás.
  ADD COLUMN nota_autor text NOT NULL DEFAULT '',
  ADD COLUMN nota_en timestamptz;
GRANT UPDATE (nota, nota_autor, nota_en) ON cliente TO parce_app;
-- El mismo alcance de lectura: el barbero, solo los clientes de sus citas.
CREATE POLICY equipo_anotar ON cliente FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia()
    AND (ctx_dueno() OR EXISTS (SELECT 1 FROM cita c WHERE c.cliente_id = cliente.id)))
  WITH CHECK (barberia_id = ctx_barberia());

ALTER TABLE cita ADD COLUMN anonimizada_en timestamptz;
GRANT SELECT (anonimizada_en) ON cita TO parce_publico;

-- Toma el candado por celular de la reserva, para que no se crucen con un borrado.
CREATE OR REPLACE FUNCTION ficha_de_celular(p_nombre text, p_apellido text, p_celular text)
RETURNS uuid LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE ficha uuid;
BEGIN
  PERFORM pg_advisory_xact_lock(hashtextextended(ctx_barberia()::text || ':' || p_celular, 0));
  INSERT INTO cliente (barberia_id, nombre, apellido, celular)
  VALUES (ctx_barberia(), p_nombre, p_apellido, p_celular)
  ON CONFLICT (barberia_id, celular) DO NOTHING;
  SELECT id INTO ficha FROM cliente
  WHERE barberia_id = ctx_barberia() AND celular = p_celular;
  RETURN ficha;
END $$;

-- La API no puede borrar fichas ni cambiar nombres: solo esto, y solo el dueño.
CREATE FUNCTION anonimizar_cliente(p_cliente uuid)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE numero text;
BEGIN
  IF NOT coalesce(ctx_dueno(), false) THEN RETURN 'no_existe'; END IF;
  SELECT celular INTO numero FROM cliente
  WHERE id = p_cliente AND barberia_id = ctx_barberia();
  IF numero IS NULL THEN RETURN 'no_existe'; END IF;
  PERFORM pg_advisory_xact_lock(hashtextextended(ctx_barberia()::text || ':' || numero, 0));
  PERFORM 1 FROM cliente WHERE id = p_cliente FOR UPDATE;
  IF NOT FOUND THEN RETURN 'no_existe'; END IF;
  IF EXISTS (SELECT 1 FROM cita
             WHERE cliente_id = p_cliente AND estado IN ('reservada', 'confirmada')
               AND lower(periodo) > now()) THEN
    RETURN 'con_citas';
  END IF;
  UPDATE cita SET nombre = 'Cliente eliminado', apellido = '', nota = '',
    cliente_id = NULL, anonimizada_en = now()
  WHERE barberia_id = ctx_barberia() AND cliente_id = p_cliente;
  DELETE FROM cliente WHERE id = p_cliente;
  RETURN 'hecho';
END $$;
REVOKE ALL ON FUNCTION anonimizar_cliente(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION anonimizar_cliente(uuid) TO parce_app;
