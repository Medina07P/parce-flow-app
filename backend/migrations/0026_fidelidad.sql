-- Fidelidad (spec 17). Los sellos y premios solo se escriben desde las funciones de aquí.
CREATE TABLE programa_fidelidad (
  barberia_id    uuid PRIMARY KEY REFERENCES barberia (id),
  activo         boolean NOT NULL DEFAULT false,
  cortes         smallint NOT NULL DEFAULT 6 CHECK (cortes BETWEEN 2 AND 20),
  descuento      smallint NOT NULL DEFAULT 100 CHECK (descuento BETWEEN 1 AND 100),
  reinicio_meses smallint CHECK (reinicio_meses BETWEEN 1 AND 24),
  activado_en    timestamptz
);

CREATE TABLE fidelidad_servicio (
  barberia_id uuid NOT NULL,
  servicio_id uuid NOT NULL,
  PRIMARY KEY (barberia_id, servicio_id),
  FOREIGN KEY (servicio_id, barberia_id) REFERENCES servicio (id, barberia_id)
);

CREATE TABLE premio (
  id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id  uuid NOT NULL,
  cliente_id   uuid NOT NULL,
  descuento    smallint NOT NULL CHECK (descuento BETWEEN 1 AND 100),
  creado_en    timestamptz NOT NULL DEFAULT now(),
  -- La cita donde se usó; vacío, está disponible.
  cita_id      uuid UNIQUE,
  servicio_id  uuid,
  valor        bigint CHECK (valor >= 0),
  aplicado_por uuid REFERENCES usuario (id),
  aplicado_en  timestamptz,
  FOREIGN KEY (cliente_id, barberia_id) REFERENCES cliente (id, barberia_id) ON DELETE CASCADE,
  FOREIGN KEY (cita_id, barberia_id) REFERENCES cita (id, barberia_id)
);
CREATE INDEX premio_cliente ON premio (cliente_id);

CREATE TABLE sello (
  cita_id     uuid PRIMARY KEY,
  barberia_id uuid NOT NULL,
  cliente_id  uuid NOT NULL,
  dia         date NOT NULL,
  -- El premio que este sello completó.
  premio_id   uuid REFERENCES premio (id) ON DELETE SET NULL,
  UNIQUE (cliente_id, dia),
  FOREIGN KEY (cita_id, barberia_id) REFERENCES cita (id, barberia_id) ON DELETE CASCADE,
  FOREIGN KEY (cliente_id, barberia_id) REFERENCES cliente (id, barberia_id) ON DELETE CASCADE
);

ALTER TABLE cita_servicio ADD COLUMN descuento bigint NOT NULL DEFAULT 0
  CHECK (descuento BETWEEN 0 AND precio);

ALTER TABLE programa_fidelidad ENABLE ROW LEVEL SECURITY;
ALTER TABLE fidelidad_servicio ENABLE ROW LEVEL SECURITY;
ALTER TABLE premio ENABLE ROW LEVEL SECURITY;
ALTER TABLE sello ENABLE ROW LEVEL SECURITY;

GRANT SELECT, INSERT, UPDATE ON programa_fidelidad TO parce_app;
GRANT SELECT, INSERT, DELETE ON fidelidad_servicio TO parce_app;
CREATE POLICY ver ON programa_fidelidad FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia());
CREATE POLICY crear ON programa_fidelidad FOR INSERT TO parce_app
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY cambiar ON programa_fidelidad FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY ver ON fidelidad_servicio FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia());
CREATE POLICY dueno ON fidelidad_servicio TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());

-- ¿Pasó el plazo sin venir? `p_excepto` es la cita que se está contando.
CREATE FUNCTION tarjeta_vencida(p_cliente uuid, p_hasta timestamptz, p_excepto uuid)
RETURNS boolean LANGUAGE sql STABLE SET search_path = public, pg_temp AS $$
  SELECT coalesce((
    SELECT (SELECT max(lower(c.periodo)) FROM cita c
            WHERE c.cliente_id = p_cliente AND c.estado = 'completada'
              AND c.id IS DISTINCT FROM p_excepto)
           < p_hasta - make_interval(months => f.reinicio_meses)
    FROM cliente cl JOIN programa_fidelidad f ON f.barberia_id = cl.barberia_id
    WHERE cl.id = p_cliente), false);
$$;

CREATE FUNCTION sellar(p_cita uuid)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE v record; nuevo uuid;
BEGIN
  SELECT c.barberia_id, c.cliente_id, lower(c.periodo) AS inicio,
         (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date AS dia, f.cortes, f.descuento
  INTO v
  FROM cita c
  JOIN barberia n ON n.id = c.barberia_id
  JOIN programa_fidelidad f ON f.barberia_id = c.barberia_id AND f.activo
  WHERE c.id = p_cita AND c.estado = 'completada' AND c.cliente_id IS NOT NULL
    AND (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date
        >= (f.activado_en AT TIME ZONE n.zona_horaria)::date
    AND NOT EXISTS (SELECT 1 FROM premio p WHERE p.cita_id = c.id)
    AND EXISTS (
      SELECT 1 FROM fidelidad_servicio fs
      WHERE fs.barberia_id = c.barberia_id AND fs.servicio_id IN (
        SELECT s.servicio_id FROM cita_servicio s WHERE s.cita_id = c.id
        UNION ALL SELECT c.servicio_id));
  IF NOT FOUND THEN RETURN; END IF;
  PERFORM pg_advisory_xact_lock(hashtextextended(v.cliente_id::text, 1));
  IF tarjeta_vencida(v.cliente_id, v.inicio, p_cita) THEN
    -- Los premios primero: al borrarlos, sus sellos quedan sueltos y caen después.
    DELETE FROM premio WHERE cliente_id = v.cliente_id AND cita_id IS NULL;
    DELETE FROM sello WHERE cliente_id = v.cliente_id AND premio_id IS NULL;
  END IF;
  INSERT INTO sello (cita_id, barberia_id, cliente_id, dia)
  VALUES (p_cita, v.barberia_id, v.cliente_id, v.dia)
  ON CONFLICT DO NOTHING;
  IF (SELECT count(*) FROM sello WHERE cliente_id = v.cliente_id AND premio_id IS NULL)
     >= v.cortes THEN
    INSERT INTO premio (barberia_id, cliente_id, descuento)
    VALUES (v.barberia_id, v.cliente_id, v.descuento) RETURNING id INTO nuevo;
    UPDATE sello SET premio_id = nuevo WHERE cita_id IN (
      SELECT cita_id FROM sello WHERE cliente_id = v.cliente_id AND premio_id IS NULL
      ORDER BY dia LIMIT v.cortes);
  END IF;
END $$;

CREATE FUNCTION quitar_sello(p_cita uuid)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE completado uuid;
BEGIN
  DELETE FROM sello WHERE cita_id = p_cita RETURNING premio_id INTO completado;
  DELETE FROM premio WHERE id = completado AND cita_id IS NULL;
END $$;

CREATE FUNCTION devolver_premio(p_cita uuid)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE p record;
BEGIN
  SELECT id, valor INTO p FROM premio WHERE cita_id = p_cita;
  IF NOT FOUND THEN RETURN; END IF;
  UPDATE cita_servicio SET descuento = 0 WHERE cita_id = p_cita AND descuento > 0;
  UPDATE cita SET precio = precio + p.valor WHERE id = p_cita;
  UPDATE premio SET cita_id = NULL, servicio_id = NULL, valor = NULL,
    aplicado_por = NULL, aplicado_en = NULL
  WHERE id = p.id;
END $$;

CREATE FUNCTION cita_fidelidad()
RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  IF OLD.estado = NEW.estado THEN RETURN NULL; END IF;
  IF NEW.estado IN ('cancelada', 'no_asistio') OR OLD.estado = 'completada' THEN
    PERFORM devolver_premio(NEW.id);
  END IF;
  IF OLD.estado = 'completada' THEN PERFORM quitar_sello(NEW.id); END IF;
  IF NEW.estado = 'completada' THEN PERFORM sellar(NEW.id); END IF;
  RETURN NULL;
END $$;
CREATE TRIGGER cita_fidelidad AFTER UPDATE OF estado ON cita
  FOR EACH ROW EXECUTE FUNCTION cita_fidelidad();

-- Cambiar los servicios rehace las filas. Al confirmar: si el premiado sigue, conserva
-- el descuento; si no, el premio queda libre.
CREATE FUNCTION servicio_premiado_quitado()
RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE p record; rebaja bigint;
BEGIN
  SELECT id, valor INTO p FROM premio
  WHERE cita_id = OLD.cita_id AND servicio_id = OLD.servicio_id;
  IF NOT FOUND THEN RETURN NULL; END IF;
  SELECT least(p.valor, precio) INTO rebaja FROM cita_servicio
  WHERE cita_id = OLD.cita_id AND servicio_id = OLD.servicio_id;
  IF FOUND THEN
    UPDATE cita_servicio SET descuento = rebaja
    WHERE cita_id = OLD.cita_id AND servicio_id = OLD.servicio_id;
    UPDATE cita SET precio = precio - rebaja WHERE id = OLD.cita_id;
    UPDATE premio SET valor = rebaja WHERE id = p.id;
  ELSE
    UPDATE premio SET cita_id = NULL, servicio_id = NULL, valor = NULL,
      aplicado_por = NULL, aplicado_en = NULL
    WHERE id = p.id;
  END IF;
  RETURN NULL;
END $$;
CREATE CONSTRAINT TRIGGER cita_servicio_premio AFTER DELETE ON cita_servicio
  DEFERRABLE INITIALLY DEFERRED
  FOR EACH ROW WHEN (OLD.descuento > 0) EXECUTE FUNCTION servicio_premiado_quitado();

CREATE FUNCTION aplicar_premio(p_cita uuid)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE v record; p record; s record; rebaja bigint;
BEGIN
  SELECT cliente_id, barbero_id, estado INTO v FROM cita
  WHERE id = p_cita AND barberia_id = ctx_barberia() FOR UPDATE;
  IF NOT FOUND OR NOT ctx_atiende(v.barbero_id) THEN RETURN 'no_existe'; END IF;
  IF EXISTS (SELECT 1 FROM premio WHERE cita_id = p_cita) THEN RETURN 'hecho'; END IF;
  IF v.estado IN ('cancelada', 'no_asistio') OR v.cliente_id IS NULL THEN
    RETURN 'sin_premio';
  END IF;
  PERFORM pg_advisory_xact_lock(hashtextextended(v.cliente_id::text, 1));
  IF tarjeta_vencida(v.cliente_id, now(), p_cita) THEN RETURN 'sin_premio'; END IF;
  SELECT pr.id, pr.descuento INTO p FROM premio pr
  WHERE pr.cliente_id = v.cliente_id AND pr.cita_id IS NULL
    AND NOT EXISTS (SELECT 1 FROM sello x WHERE x.premio_id = pr.id AND x.cita_id = p_cita)
  ORDER BY pr.creado_en, pr.id LIMIT 1 FOR UPDATE;
  IF NOT FOUND THEN RETURN 'sin_premio'; END IF;
  SELECT cs.servicio_id, cs.precio INTO s
  FROM cita_servicio cs
  JOIN fidelidad_servicio fs
    ON fs.barberia_id = cs.barberia_id AND fs.servicio_id = cs.servicio_id
  WHERE cs.cita_id = p_cita ORDER BY cs.precio DESC, cs.orden LIMIT 1;
  IF NOT FOUND THEN RETURN 'sin_premio'; END IF;
  rebaja := s.precio * p.descuento / 100;
  UPDATE premio SET cita_id = p_cita, servicio_id = s.servicio_id, valor = rebaja,
    aplicado_por = ctx_usuario(), aplicado_en = now()
  WHERE id = p.id;
  UPDATE cita_servicio SET descuento = rebaja
  WHERE cita_id = p_cita AND servicio_id = s.servicio_id;
  UPDATE cita SET precio = precio - rebaja WHERE id = p_cita;
  PERFORM quitar_sello(p_cita);
  RETURN 'hecho';
END $$;

CREATE FUNCTION quitar_premio(p_cita uuid)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE barbero uuid;
BEGIN
  SELECT barbero_id INTO barbero FROM cita
  WHERE id = p_cita AND barberia_id = ctx_barberia() FOR UPDATE;
  IF NOT FOUND OR NOT ctx_atiende(barbero) THEN RETURN 'no_existe'; END IF;
  PERFORM devolver_premio(p_cita);
  PERFORM sellar(p_cita);
  RETURN 'hecho';
END $$;

CREATE FUNCTION fidelidad_de_cita(p_cita uuid)
RETURNS TABLE (activo boolean, sellos int, cortes smallint, premio smallint,
               aplicado smallint, valor bigint, participa boolean)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT coalesce(f.activo, false) AND c.cliente_id IS NOT NULL,
    CASE WHEN v.vencida THEN 0 ELSE (SELECT count(*)::int FROM sello s
      WHERE s.cliente_id = c.cliente_id AND s.premio_id IS NULL) END,
    coalesce(f.cortes, 6::smallint),
    CASE WHEN v.vencida OR c.estado IN ('cancelada', 'no_asistio') THEN NULL ELSE (
      SELECT pr.descuento FROM premio pr
      WHERE pr.cliente_id = c.cliente_id AND pr.cita_id IS NULL
        AND NOT EXISTS (SELECT 1 FROM sello x WHERE x.premio_id = pr.id AND x.cita_id = c.id)
      ORDER BY pr.creado_en, pr.id LIMIT 1) END,
    u.descuento, u.valor,
    EXISTS (SELECT 1 FROM cita_servicio cs JOIN fidelidad_servicio fs
              ON fs.barberia_id = cs.barberia_id AND fs.servicio_id = cs.servicio_id
            WHERE cs.cita_id = c.id)
  FROM cita c
  CROSS JOIN LATERAL (SELECT tarjeta_vencida(c.cliente_id, now(), c.id) AS vencida) v
  LEFT JOIN programa_fidelidad f ON f.barberia_id = c.barberia_id
  LEFT JOIN premio u ON u.cita_id = c.id
  WHERE c.id = p_cita AND c.barberia_id = ctx_barberia() AND ctx_atiende(c.barbero_id);
$$;

CREATE FUNCTION fidelidad_de_cliente(p_cliente uuid)
RETURNS TABLE (activo boolean, sellos int, cortes smallint)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT coalesce(f.activo, false),
    CASE WHEN tarjeta_vencida(cl.id, now(), NULL) THEN 0 ELSE (SELECT count(*)::int
      FROM sello s WHERE s.cliente_id = cl.id AND s.premio_id IS NULL) END,
    coalesce(f.cortes, 6::smallint)
  FROM cliente cl
  LEFT JOIN programa_fidelidad f ON f.barberia_id = cl.barberia_id
  WHERE cl.id = p_cliente AND cl.barberia_id = ctx_barberia() AND ctx_dueno();
$$;

CREATE FUNCTION premios_de(p_cliente uuid)
RETURNS TABLE (descuento smallint, ganado date, usado date)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT p.descuento, (p.creado_en AT TIME ZONE n.zona_horaria)::date,
         (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date
  FROM premio p
  JOIN barberia n ON n.id = p.barberia_id
  LEFT JOIN cita c ON c.id = p.cita_id
  WHERE p.cliente_id = p_cliente AND p.barberia_id = ctx_barberia() AND ctx_dueno()
    AND (p.cita_id IS NOT NULL OR NOT tarjeta_vencida(p_cliente, now(), NULL))
  ORDER BY p.creado_en DESC, p.id;
$$;

REVOKE ALL ON FUNCTION tarjeta_vencida(uuid, timestamptz, uuid), sellar(uuid),
  quitar_sello(uuid), devolver_premio(uuid), aplicar_premio(uuid), quitar_premio(uuid),
  fidelidad_de_cita(uuid), fidelidad_de_cliente(uuid), premios_de(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION aplicar_premio(uuid), quitar_premio(uuid),
  fidelidad_de_cita(uuid), fidelidad_de_cliente(uuid), premios_de(uuid) TO parce_app;
