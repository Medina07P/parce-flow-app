-- Caja y comisiones (spec 22). La comisión la calcula la base, para que ningún camino la salte.
CREATE TABLE caja (
  barberia_id uuid PRIMARY KEY REFERENCES barberia (id),
  activa      boolean NOT NULL DEFAULT false,
  base        text NOT NULL DEFAULT 'completo' CHECK (base IN ('completo', 'cobrado'))
);

-- Sin servicio es el general del barbero.
CREATE TABLE caja_porcentaje (
  barberia_id uuid NOT NULL,
  barbero_id  uuid NOT NULL,
  servicio_id uuid,
  porcentaje  smallint NOT NULL CHECK (porcentaje BETWEEN 1 AND 100),
  UNIQUE NULLS NOT DISTINCT (barbero_id, servicio_id),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  FOREIGN KEY (servicio_id, barberia_id) REFERENCES servicio (id, barberia_id)
);

-- `en_caja`: se marcó atendida con la caja encendida.
ALTER TABLE cita
  ADD COLUMN en_caja boolean NOT NULL DEFAULT false,
  ADD COLUMN medio_pago text
    CHECK (medio_pago IN ('efectivo', 'nequi', 'daviplata', 'tarjeta'));
ALTER TABLE cita_servicio
  ADD COLUMN porcentaje smallint,
  ADD COLUMN comision bigint CHECK (comision >= 0);

ALTER TABLE caja ENABLE ROW LEVEL SECURITY;
ALTER TABLE caja_porcentaje ENABLE ROW LEVEL SECURITY;
GRANT SELECT, INSERT, UPDATE ON caja TO parce_app;
GRANT SELECT, INSERT, DELETE ON caja_porcentaje TO parce_app;
GRANT UPDATE (medio_pago) ON cita TO parce_app;

-- Las rutas públicas no ven las comisiones.
REVOKE SELECT ON cita_servicio FROM parce_publico;
GRANT SELECT (barberia_id, cita_id, servicio_id, orden, precio, duracion_min, descuento)
  ON cita_servicio TO parce_publico;

CREATE POLICY ver ON caja FOR SELECT TO parce_app USING (barberia_id = ctx_barberia());
CREATE POLICY crear ON caja FOR INSERT TO parce_app
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY cambiar ON caja FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY ver ON caja_porcentaje FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id));
CREATE POLICY dueno ON caja_porcentaje TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());

CREATE FUNCTION cita_marca_caja()
RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  IF NEW.estado <> OLD.estado THEN
    NEW.en_caja := NEW.estado = 'completada'
      AND EXISTS (SELECT 1 FROM caja WHERE barberia_id = NEW.barberia_id AND activa);
    IF NOT NEW.en_caja THEN NEW.medio_pago := NULL; END IF;
  END IF;
  RETURN NEW;
END $$;
CREATE TRIGGER cita_marca_caja BEFORE UPDATE OF estado ON cita
  FOR EACH ROW EXECUTE FUNCTION cita_marca_caja();

-- Deja la comisión de cada servicio como corresponde hoy; fuera de caja, vacía.
CREATE FUNCTION comisionar(p_cita uuid)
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
    WHERE c.id = p_cita) v
  WHERE s.cita_id = p_cita AND s.servicio_id = v.servicio_id;
$$;

CREATE FUNCTION comision_al_marcar()
RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  IF OLD.estado <> NEW.estado THEN PERFORM comisionar(NEW.id); END IF;
  RETURN NULL;
END $$;

CREATE FUNCTION comision_al_cambiar_servicios()
RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  PERFORM comisionar(NEW.cita_id);
  RETURN NULL;
END $$;

-- Diferidos: al confirmar, los premios ya dejaron su descuento puesto.
CREATE CONSTRAINT TRIGGER cita_comision AFTER UPDATE OF estado ON cita
  DEFERRABLE INITIALLY DEFERRED
  FOR EACH ROW EXECUTE FUNCTION comision_al_marcar();
CREATE CONSTRAINT TRIGGER cita_servicio_comision
  AFTER INSERT OR UPDATE OF precio, descuento ON cita_servicio
  DEFERRABLE INITIALLY DEFERRED
  FOR EACH ROW EXECUTE FUNCTION comision_al_cambiar_servicios();

-- «Aplicar también a lo que no se ha pagado».
CREATE FUNCTION recalcular_comisiones()
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT comisionar(id) FROM cita
  WHERE barberia_id = ctx_barberia() AND en_caja AND ctx_dueno();
$$;

REVOKE ALL ON FUNCTION comisionar(uuid), recalcular_comisiones() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION recalcular_comisiones() TO parce_app;
