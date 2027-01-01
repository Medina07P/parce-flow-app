-- Vales, gastos y pagos a barberos (spec 22, tanda 2).
CREATE TABLE caja_pago (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL,
  barbero_id  uuid NOT NULL,
  comision    bigint NOT NULL CHECK (comision > 0),
  vales       bigint NOT NULL CHECK (vales >= 0 AND vales <= comision),
  valor       bigint NOT NULL GENERATED ALWAYS AS (comision - vales) STORED,
  medio       text NOT NULL CHECK (medio IN ('efectivo', 'nequi', 'daviplata', 'tarjeta')),
  clave       uuid NOT NULL,
  -- `clock_timestamp` para que «el último» no empate.
  creado_en   timestamptz NOT NULL DEFAULT clock_timestamp(),
  UNIQUE (barberia_id, clave),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id)
);

CREATE TABLE caja_salida (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  tipo        text NOT NULL CHECK (tipo IN ('vale', 'gasto')),
  barbero_id  uuid,
  valor       bigint NOT NULL CHECK (valor > 0),
  medio       text NOT NULL CHECK (medio IN ('efectivo', 'nequi', 'daviplata', 'tarjeta')),
  nota        text CHECK (char_length(nota) <= 100),
  clave       uuid NOT NULL,
  creado_en   timestamptz NOT NULL DEFAULT clock_timestamp(),
  -- El pago que descontó el vale.
  pago_id     uuid REFERENCES caja_pago (id) ON DELETE SET NULL,
  UNIQUE (barberia_id, clave),
  CHECK ((tipo = 'vale') = (barbero_id IS NOT NULL)),
  CHECK (pago_id IS NULL OR tipo = 'vale'),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id)
);

ALTER TABLE cita ADD COLUMN pago_id uuid REFERENCES caja_pago (id) ON DELETE SET NULL;
CREATE INDEX cita_por_pagar ON cita (barbero_id) WHERE en_caja AND pago_id IS NULL;
CREATE INDEX cita_de_un_pago ON cita (pago_id) WHERE pago_id IS NOT NULL;

ALTER TABLE caja_pago ENABLE ROW LEVEL SECURITY;
ALTER TABLE caja_salida ENABLE ROW LEVEL SECURITY;
-- Los pagos solo los escriben las funciones de abajo.
GRANT SELECT ON caja_pago TO parce_app;
GRANT SELECT, INSERT, DELETE ON caja_salida TO parce_app;
CREATE POLICY ver ON caja_pago FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id));
CREATE POLICY ver ON caja_salida FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id));
CREATE POLICY crear ON caja_salida FOR INSERT TO parce_app
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno() AND pago_id IS NULL);
CREATE POLICY borrar ON caja_salida FOR DELETE TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_dueno() AND pago_id IS NULL);

-- Lo pagado no se mueve, venga de donde venga el cambio.
CREATE FUNCTION cita_pagada_no_cambia()
RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  IF OLD.pago_id IS NOT NULL AND (NEW.estado <> OLD.estado OR NEW.precio <> OLD.precio
     OR NEW.barbero_id <> OLD.barbero_id) THEN
    RAISE EXCEPTION 'cita pagada' USING ERRCODE = 'PF001';
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_pagada BEFORE UPDATE OF estado, precio, barbero_id ON cita
  FOR EACH ROW EXECUTE FUNCTION cita_pagada_no_cambia();

CREATE FUNCTION servicio_pagado_no_cambia()
RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE v_cita uuid;
BEGIN
  IF TG_OP = 'DELETE' THEN v_cita := OLD.cita_id; ELSE v_cita := NEW.cita_id; END IF;
  IF EXISTS (SELECT 1 FROM cita WHERE id = v_cita AND pago_id IS NOT NULL) THEN
    RAISE EXCEPTION 'cita pagada' USING ERRCODE = 'PF001';
  END IF;
  IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER servicio_pagado BEFORE INSERT OR DELETE OR UPDATE OF precio, descuento
  ON cita_servicio FOR EACH ROW EXECUTE FUNCTION servicio_pagado_no_cambia();

-- La de 0031, que ahora no toca lo pagado.
CREATE OR REPLACE FUNCTION comisionar(p_cita uuid)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cita_servicio s SET
    porcentaje = v.porcentaje,
    comision = (s.precio - v.rebaja) * v.porcentaje / 100
  FROM (
    SELECT l.servicio_id,
      CASE WHEN c.en_caja THEN coalesce(
        (SELECT p.porcentaje FROM caja_porcentaje p
         WHERE p.barbero_id = c.barbero_id AND p.servicio_id = l.servicio_id),
        (SELECT p.porcentaje FROM caja_porcentaje p
         WHERE p.barbero_id = c.barbero_id AND p.servicio_id IS NULL)) END AS porcentaje,
      CASE WHEN k.base = 'cobrado' THEN l.descuento ELSE 0 END AS rebaja
    FROM cita c
    JOIN cita_servicio l ON l.cita_id = c.id
    LEFT JOIN caja k ON k.barberia_id = c.barberia_id
    WHERE c.id = p_cita AND c.pago_id IS NULL) v
  WHERE s.cita_id = p_cita AND s.servicio_id = v.servicio_id;
$$;

-- `p_comision` y `p_vales` son lo que la pantalla mostraba: si ya no es así, no paga.
CREATE FUNCTION pagar_barbero(
  p_barbero uuid, p_comision bigint, p_vales bigint, p_medio text, p_clave uuid)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE v_citas uuid[]; v_salidas uuid[]; v_comision bigint; v_vales bigint; v_pago uuid;
BEGIN
  IF NOT ctx_dueno() OR NOT EXISTS (
    SELECT 1 FROM barbero WHERE id = p_barbero AND barberia_id = ctx_barberia()) THEN
    RETURN 'no_existe';
  END IF;
  PERFORM pg_advisory_xact_lock(hashtextextended(p_barbero::text, 2));
  IF EXISTS (SELECT 1 FROM caja_pago
             WHERE barberia_id = ctx_barberia() AND clave = p_clave) THEN
    RETURN 'repetido';
  END IF;
  SELECT array_agg(x.id), coalesce(sum(x.comision), 0) INTO v_citas, v_comision
  FROM (
    SELECT c.id, (SELECT coalesce(sum(s.comision), 0) FROM cita_servicio s
                  WHERE s.cita_id = c.id) AS comision
    FROM cita c
    WHERE c.barberia_id = ctx_barberia() AND c.barbero_id = p_barbero
      AND c.en_caja AND c.pago_id IS NULL
    FOR UPDATE) x
  WHERE x.comision > 0;
  SELECT array_agg(x.id), coalesce(sum(x.valor), 0) INTO v_salidas, v_vales
  FROM (
    SELECT id, valor FROM caja_salida
    WHERE barberia_id = ctx_barberia() AND barbero_id = p_barbero AND pago_id IS NULL
    FOR UPDATE) x;
  IF v_comision <> p_comision OR v_vales <> p_vales
     OR v_comision = 0 OR v_vales > v_comision THEN
    RETURN 'cambio';
  END IF;
  INSERT INTO caja_pago (barberia_id, barbero_id, comision, vales, medio, clave)
  VALUES (ctx_barberia(), p_barbero, v_comision, v_vales, p_medio, p_clave)
  RETURNING id INTO v_pago;
  UPDATE cita SET pago_id = v_pago WHERE id = ANY(v_citas);
  UPDATE caja_salida SET pago_id = v_pago WHERE id = ANY(v_salidas);
  RETURN 'hecho';
END $$;

-- Al borrarlo, sus citas y vales quedan pendientes por las llaves foráneas.
CREATE FUNCTION anular_pago(p_pago uuid)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE v record;
BEGIN
  SELECT barbero_id, creado_en INTO v FROM caja_pago
  WHERE id = p_pago AND barberia_id = ctx_barberia() AND ctx_dueno();
  IF NOT FOUND THEN RETURN 'no_existe'; END IF;
  PERFORM pg_advisory_xact_lock(hashtextextended(v.barbero_id::text, 2));
  IF EXISTS (SELECT 1 FROM caja_pago
             WHERE barbero_id = v.barbero_id AND creado_en > v.creado_en) THEN
    RETURN 'cambio';
  END IF;
  DELETE FROM caja_pago WHERE id = p_pago;
  RETURN 'hecho';
END $$;

REVOKE ALL ON FUNCTION pagar_barbero(uuid, bigint, bigint, text, uuid), anular_pago(uuid)
  FROM PUBLIC;
GRANT EXECUTE ON FUNCTION pagar_barbero(uuid, bigint, bigint, text, uuid), anular_pago(uuid)
  TO parce_app;
