-- Corregir una ficha (spec 27). La API no puede cambiar nombres: solo esto, y solo el dueño.
CREATE FUNCTION editar_cliente(
  p_cliente uuid, p_nombre text, p_apellido text, p_celular text,
  OUT resultado text, OUT otro text)
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE antes cliente%ROWTYPE;
BEGIN
  resultado := 'no_existe';
  IF NOT coalesce(ctx_dueno(), false) THEN RETURN; END IF;
  SELECT * INTO antes FROM cliente WHERE id = p_cliente AND barberia_id = ctx_barberia();
  IF NOT FOUND THEN RETURN; END IF;
  -- El candado por celular de la reserva, el viejo y el nuevo, siempre en el mismo orden.
  PERFORM pg_advisory_xact_lock(
    hashtextextended(ctx_barberia()::text || ':' || least(antes.celular, p_celular), 0));
  PERFORM pg_advisory_xact_lock(
    hashtextextended(ctx_barberia()::text || ':' || greatest(antes.celular, p_celular), 0));
  SELECT * INTO antes FROM cliente WHERE id = p_cliente FOR UPDATE;
  IF NOT FOUND THEN RETURN; END IF;

  SELECT btrim(nombre || ' ' || apellido) INTO otro FROM cliente
  WHERE barberia_id = ctx_barberia() AND celular = p_celular AND id <> p_cliente;
  IF FOUND THEN
    resultado := 'celular_repetido';
    RETURN;
  END IF;

  UPDATE cliente SET nombre = p_nombre, apellido = p_apellido, celular = p_celular
  WHERE id = p_cliente;
  -- Solo las citas que llevaban el nombre anterior: las reservadas para otra persona se quedan.
  WITH corregidas AS (
    UPDATE cita SET nombre = p_nombre, apellido = p_apellido
    WHERE barberia_id = ctx_barberia() AND cliente_id = p_cliente
      AND lower(nombre) = lower(antes.nombre) AND lower(apellido) = lower(antes.apellido)
    RETURNING id)
  UPDATE calificacion SET nombre = left(split_part(p_nombre, ' ', 1), 60)
  WHERE cita_id IN (SELECT id FROM corregidas) AND nombre <> '';
  resultado := 'hecho';
END $$;
REVOKE ALL ON FUNCTION editar_cliente(uuid, text, text, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION editar_cliente(uuid, text, text, text) TO parce_app;
