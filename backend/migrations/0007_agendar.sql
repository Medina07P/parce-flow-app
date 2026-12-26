-- El dueño le activa a un barbero agendar y mover sus propias citas (spec 07d, tanda 2).
ALTER TABLE membresia ADD COLUMN puede_agendar boolean NOT NULL DEFAULT false;
GRANT UPDATE (puede_agendar) ON membresia TO parce_app;

-- Desde el panel se puede anotar sin apellido y sin celular.
ALTER TABLE cliente DROP CONSTRAINT cliente_apellido_check,
  ADD CONSTRAINT cliente_apellido_check CHECK (char_length(apellido) <= 80);
ALTER TABLE cita DROP CONSTRAINT cita_apellido_check,
  ADD CONSTRAINT cita_apellido_check CHECK (char_length(apellido) <= 80);
ALTER TABLE cita
  ALTER COLUMN cliente_id DROP NOT NULL,
  ALTER COLUMN autorizada_en DROP NOT NULL,
  ALTER COLUMN autorizacion_version DROP NOT NULL,
  ADD COLUMN autorizada_por uuid REFERENCES usuario (id),
  ADD CONSTRAINT cita_cliente_autorizado CHECK (
    cliente_id IS NULL OR (autorizada_en IS NOT NULL AND autorizacion_version IS NOT NULL));

GRANT INSERT ON cita TO parce_app;
GRANT UPDATE (barbero_id, servicio_id, periodo, precio, duracion_min) ON cita TO parce_app;
CREATE POLICY equipo_crear ON cita FOR INSERT TO parce_app
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id) AND estado = 'confirmada');

-- El barbero no ve la ficha de un cliente hasta que exista su cita, así que no puede
-- buscarla por celular. Esto la busca o la crea en la barbería de la sesión, sin tocarla.
CREATE FUNCTION ficha_de_celular(p_nombre text, p_apellido text, p_celular text)
RETURNS uuid LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE ficha uuid;
BEGIN
  INSERT INTO cliente (barberia_id, nombre, apellido, celular)
  VALUES (ctx_barberia(), p_nombre, p_apellido, p_celular)
  ON CONFLICT (barberia_id, celular) DO NOTHING;
  SELECT id INTO ficha FROM cliente
  WHERE barberia_id = ctx_barberia() AND celular = p_celular;
  RETURN ficha;
END $$;
REVOKE ALL ON FUNCTION ficha_de_celular(text, text, text) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION ficha_de_celular(text, text, text) TO parce_app;
