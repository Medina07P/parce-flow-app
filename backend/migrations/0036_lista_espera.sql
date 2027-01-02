-- Lista de espera (spec 31).
CREATE TABLE espera (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  fecha       date NOT NULL,
  nombre      text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  celular     text NOT NULL CHECK (char_length(celular) <= 20),
  -- Vacío es «cualquiera».
  barbero_id  uuid,
  servicios   uuid[] NOT NULL CHECK (cardinality(servicios) BETWEEN 1 AND 4),
  autorizacion_version text NOT NULL,
  creada_en   timestamptz NOT NULL DEFAULT now(),
  UNIQUE (barberia_id, celular, fecha),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id)
);
CREATE INDEX espera_dia ON espera (barberia_id, fecha, creada_en);
ALTER TABLE espera ENABLE ROW LEVEL SECURITY;
GRANT SELECT, DELETE ON espera TO parce_app;
-- El barbero: lo que lo pide a él o a «cualquiera».
CREATE POLICY equipo ON espera TO parce_app
  USING (barberia_id = ctx_barberia() AND (barbero_id IS NULL OR ctx_atiende(barbero_id)));

-- De todas las barberías: no hay tarea diaria, así que la limpia quien pase.
CREATE FUNCTION borrar_espera_pasada() RETURNS void
LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  DELETE FROM espera e USING barberia n
  WHERE n.id = e.barberia_id AND e.fecha < (now() AT TIME ZONE n.zona_horaria)::date;
$$;

CREATE FUNCTION anotar_espera(
  p_fecha date, p_nombre text, p_celular text, p_barbero uuid, p_servicios uuid[],
  p_version text, p_maximo int)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  -- El mismo candado por celular de la reserva.
  PERFORM pg_advisory_xact_lock(hashtextextended(ctx_barberia()::text || ':' || p_celular, 0));
  PERFORM borrar_espera_pasada();
  IF EXISTS (SELECT 1 FROM espera WHERE barberia_id = ctx_barberia()
             AND celular = p_celular AND fecha = p_fecha) THEN
    RETURN 'hecho';
  END IF;
  IF (SELECT count(*) FROM espera
      WHERE barberia_id = ctx_barberia() AND celular = p_celular) >= p_maximo THEN
    RETURN 'limite';
  END IF;
  INSERT INTO espera (barberia_id, fecha, nombre, celular, barbero_id, servicios,
                      autorizacion_version)
  VALUES (ctx_barberia(), p_fecha, p_nombre, p_celular, p_barbero, p_servicios, p_version);
  RETURN 'hecho';
END $$;

-- Cubre anonimizar y repetir los borrados sobre una copia restaurada.
CREATE FUNCTION espera_olvida_cliente() RETURNS trigger
LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  DELETE FROM espera WHERE barberia_id = OLD.barberia_id AND celular = OLD.celular;
  RETURN OLD;
END $$;
CREATE TRIGGER cliente_sale_de_espera AFTER DELETE ON cliente
  FOR EACH ROW EXECUTE FUNCTION espera_olvida_cliente();

-- Cuántos esperan el cupo de la cita presentada.
CREATE FUNCTION espera_de_cita() RETURNS bigint
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT count(*) FROM cita c
  JOIN barberia n ON n.id = c.barberia_id
  JOIN espera e ON e.barberia_id = c.barberia_id
    AND e.fecha = (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date
    AND (e.barbero_id IS NULL OR e.barbero_id = c.barbero_id)
  WHERE c.barberia_id = ctx_barberia() AND c.id::text = current_setting('app.cita', true)
    AND lower(c.periodo) > now();
$$;
REVOKE ALL ON FUNCTION espera_de_cita() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION espera_de_cita() TO parce_publico;

REVOKE ALL ON FUNCTION borrar_espera_pasada(),
  anotar_espera(date, text, text, uuid, uuid[], text, int) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION borrar_espera_pasada() TO parce_app;
GRANT EXECUTE ON FUNCTION anotar_espera(date, text, text, uuid, uuid[], text, int)
  TO parce_publico;
