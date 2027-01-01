-- Cortesía de cumpleaños (spec 17, tanda 3).
ALTER TABLE programa_fidelidad
  ADD COLUMN cumple_activo boolean NOT NULL DEFAULT false,
  ADD COLUMN cumple_descuento smallint CHECK (cumple_descuento BETWEEN 1 AND 100),
  ADD COLUMN cumple_texto text CHECK (char_length(cumple_texto) BETWEEN 1 AND 80),
  ADD CONSTRAINT cortesia_completa
    CHECK (NOT cumple_activo OR num_nonnulls(cumple_descuento, cumple_texto) = 1);
GRANT SELECT (cumple_activo, cumple_descuento, cumple_texto) ON programa_fidelidad
  TO parce_publico;

ALTER TABLE cliente
  ADD COLUMN cumple_dia smallint,
  ADD COLUMN cumple_mes smallint,
  ADD COLUMN cumple_en timestamptz,
  ADD CONSTRAINT cliente_cumple CHECK (
    num_nonnulls(cumple_dia, cumple_mes, cumple_en) IN (0, 3)
    AND (cumple_dia IS NULL OR (cumple_mes BETWEEN 1 AND 12 AND cumple_dia BETWEEN 1 AND
      (ARRAY[31,29,31,30,31,30,31,31,30,31,30,31])[cumple_mes])));

-- Una cortesía es un premio que nace al aplicarlo y se borra al quitarlo.
ALTER TABLE premio
  ADD COLUMN tipo text NOT NULL DEFAULT 'fidelidad' CHECK (tipo IN ('fidelidad', 'cumpleanos')),
  ADD COLUMN texto text,
  ADD COLUMN anio smallint,
  ALTER COLUMN descuento DROP NOT NULL,
  ADD CONSTRAINT premio_por_tipo CHECK (
    (tipo = 'fidelidad' AND descuento IS NOT NULL AND texto IS NULL AND anio IS NULL)
    OR (tipo = 'cumpleanos' AND cita_id IS NOT NULL AND anio IS NOT NULL
        AND num_nonnulls(descuento, texto) = 1)),
  DROP CONSTRAINT premio_cita_id_key,
  ADD CONSTRAINT premio_cita_tipo UNIQUE (cita_id, tipo);
CREATE UNIQUE INDEX premio_cumple_anual ON premio (cliente_id, anio) WHERE tipo = 'cumpleanos';

CREATE FUNCTION fecha_cumple(p_dia smallint, p_mes smallint, p_anio int)
RETURNS date LANGUAGE sql IMMUTABLE AS $$
  SELECT CASE WHEN p_mes = 2 AND p_dia = 29
               AND extract(day FROM make_date(p_anio, 3, 1) - 1) = 28
         THEN make_date(p_anio, 2, 28) ELSE make_date(p_anio, p_mes, p_dia) END;
$$;

-- El año del cumpleaños cuya ventana contiene `p_fecha`; vacío si no vale.
CREATE FUNCTION cumple_ano(p_dia smallint, p_mes smallint, p_anotado date, p_fecha date)
RETURNS int LANGUAGE sql IMMUTABLE AS $$
  SELECT a FROM generate_series(extract(year FROM p_fecha)::int - 1,
                                extract(year FROM p_fecha)::int + 1) a
  WHERE p_fecha BETWEEN fecha_cumple(p_dia, p_mes, a) - 3 AND fecha_cumple(p_dia, p_mes, a) + 3
    AND p_anotado <= fecha_cumple(p_dia, p_mes, a) - 7;
$$;

-- Lo que anota el cliente al reservar: no reemplaza lo guardado.
CREATE FUNCTION anotar_cumple(p_cita uuid, p_dia smallint, p_mes smallint)
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cliente cl SET cumple_dia = p_dia, cumple_mes = p_mes, cumple_en = now()
  FROM cita c JOIN programa_fidelidad f
    ON f.barberia_id = c.barberia_id AND f.cumple_activo
  WHERE c.id = p_cita AND c.barberia_id = ctx_barberia() AND cl.id = c.cliente_id
    AND cl.cumple_dia IS NULL;
$$;

CREATE FUNCTION guardar_cumple(p_cliente uuid, p_dia smallint, p_mes smallint)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  IF NOT coalesce(ctx_dueno(), false) THEN RETURN 'no_existe'; END IF;
  UPDATE cliente SET cumple_dia = p_dia, cumple_mes = p_mes,
    cumple_en = CASE
      WHEN p_dia IS NULL THEN NULL
      WHEN cumple_dia = p_dia AND cumple_mes = p_mes THEN cumple_en
      ELSE now() END
  WHERE id = p_cliente AND barberia_id = ctx_barberia();
  RETURN CASE WHEN FOUND THEN 'hecho' ELSE 'no_existe' END;
END $$;

CREATE FUNCTION devolver_cortesia(p_cita uuid)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE p record;
BEGIN
  SELECT servicio_id, valor INTO p FROM premio WHERE cita_id = p_cita AND tipo = 'cumpleanos';
  IF NOT FOUND THEN RETURN; END IF;
  IF p.servicio_id IS NOT NULL THEN
    UPDATE cita_servicio SET descuento = 0
    WHERE cita_id = p_cita AND servicio_id = p.servicio_id;
    UPDATE cita SET precio = precio + p.valor WHERE id = p_cita;
  END IF;
  DELETE FROM premio WHERE cita_id = p_cita AND tipo = 'cumpleanos';
END $$;

CREATE OR REPLACE FUNCTION devolver_premio(p_cita uuid)
RETURNS void LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE p record;
BEGIN
  SELECT id, servicio_id, valor INTO p FROM premio
  WHERE cita_id = p_cita AND tipo = 'fidelidad';
  IF NOT FOUND THEN RETURN; END IF;
  UPDATE cita_servicio SET descuento = 0
  WHERE cita_id = p_cita AND servicio_id = p.servicio_id;
  UPDATE cita SET precio = precio + p.valor WHERE id = p_cita;
  UPDATE premio SET cita_id = NULL, servicio_id = NULL, valor = NULL,
    aplicado_por = NULL, aplicado_en = NULL
  WHERE id = p.id;
END $$;

CREATE OR REPLACE FUNCTION cita_fidelidad()
RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
BEGIN
  IF OLD.estado = NEW.estado THEN RETURN NULL; END IF;
  IF NEW.estado IN ('cancelada', 'no_asistio') OR OLD.estado = 'completada' THEN
    PERFORM devolver_premio(NEW.id);
    PERFORM devolver_cortesia(NEW.id);
  END IF;
  IF OLD.estado = 'completada' THEN PERFORM quitar_sello(NEW.id); END IF;
  IF NEW.estado = 'completada' THEN PERFORM sellar(NEW.id); END IF;
  RETURN NULL;
END $$;

CREATE OR REPLACE FUNCTION servicio_premiado_quitado()
RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE p record; rebaja bigint;
BEGIN
  SELECT id, tipo, valor INTO p FROM premio
  WHERE cita_id = OLD.cita_id AND servicio_id = OLD.servicio_id;
  IF NOT FOUND THEN RETURN NULL; END IF;
  SELECT least(p.valor, precio) INTO rebaja FROM cita_servicio
  WHERE cita_id = OLD.cita_id AND servicio_id = OLD.servicio_id;
  IF FOUND THEN
    UPDATE cita_servicio SET descuento = rebaja
    WHERE cita_id = OLD.cita_id AND servicio_id = OLD.servicio_id;
    UPDATE cita SET precio = precio - rebaja WHERE id = OLD.cita_id;
    UPDATE premio SET valor = rebaja WHERE id = p.id;
  ELSIF p.tipo = 'cumpleanos' THEN
    DELETE FROM premio WHERE id = p.id;
  ELSE
    UPDATE premio SET cita_id = NULL, servicio_id = NULL, valor = NULL,
      aplicado_por = NULL, aplicado_en = NULL
    WHERE id = p.id;
  END IF;
  RETURN NULL;
END $$;

CREATE FUNCTION aplicar_cortesia(p_cita uuid)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE v record; f record; servicio uuid; importe bigint; rebaja bigint;
BEGIN
  SELECT c.cliente_id, c.barbero_id, c.estado,
         (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date AS dia, n.zona_horaria
  INTO v FROM cita c JOIN barberia n ON n.id = c.barberia_id
  WHERE c.id = p_cita AND c.barberia_id = ctx_barberia() FOR UPDATE OF c;
  IF NOT FOUND OR NOT ctx_atiende(v.barbero_id) THEN RETURN 'no_existe'; END IF;
  IF EXISTS (SELECT 1 FROM premio WHERE cita_id = p_cita AND tipo = 'cumpleanos') THEN
    RETURN 'hecho';
  END IF;
  IF v.estado IN ('cancelada', 'no_asistio') OR v.cliente_id IS NULL THEN
    RETURN 'sin_premio';
  END IF;
  PERFORM pg_advisory_xact_lock(hashtextextended(v.cliente_id::text, 1));
  SELECT x.descuento, x.texto, x.anio INTO f
  FROM (
    SELECT pf.cumple_descuento AS descuento, pf.cumple_texto AS texto,
      cumple_ano(cl.cumple_dia, cl.cumple_mes,
                 (cl.cumple_en AT TIME ZONE v.zona_horaria)::date, v.dia) AS anio
    FROM cliente cl JOIN programa_fidelidad pf
      ON pf.barberia_id = cl.barberia_id AND pf.cumple_activo
    WHERE cl.id = v.cliente_id) x;
  IF NOT FOUND OR f.anio IS NULL OR EXISTS (
    SELECT 1 FROM premio
    WHERE cliente_id = v.cliente_id AND tipo = 'cumpleanos' AND anio = f.anio) THEN
    RETURN 'sin_premio';
  END IF;
  IF f.descuento IS NOT NULL THEN
    IF EXISTS (SELECT 1 FROM premio WHERE cita_id = p_cita AND descuento IS NOT NULL) THEN
      RETURN 'sin_premio';
    END IF;
    SELECT cs.servicio_id, cs.precio INTO servicio, importe
    FROM cita_servicio cs
    JOIN fidelidad_servicio fs
      ON fs.barberia_id = cs.barberia_id AND fs.servicio_id = cs.servicio_id
    WHERE cs.cita_id = p_cita ORDER BY cs.precio DESC, cs.orden LIMIT 1;
    IF NOT FOUND THEN RETURN 'sin_premio'; END IF;
    rebaja := importe * f.descuento / 100;
  END IF;
  INSERT INTO premio (barberia_id, cliente_id, tipo, descuento, texto, anio, cita_id,
                      servicio_id, valor, aplicado_por, aplicado_en)
  VALUES (ctx_barberia(), v.cliente_id, 'cumpleanos', f.descuento, f.texto, f.anio, p_cita,
          servicio, rebaja, ctx_usuario(), now());
  IF rebaja IS NOT NULL THEN
    UPDATE cita_servicio SET descuento = rebaja
    WHERE cita_id = p_cita AND servicio_id = servicio;
    UPDATE cita SET precio = precio - rebaja WHERE id = p_cita;
  END IF;
  RETURN 'hecho';
END $$;

CREATE FUNCTION quitar_cortesia(p_cita uuid)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE barbero uuid;
BEGIN
  SELECT barbero_id INTO barbero FROM cita
  WHERE id = p_cita AND barberia_id = ctx_barberia() FOR UPDATE;
  IF NOT FOUND OR NOT ctx_atiende(barbero) THEN RETURN 'no_existe'; END IF;
  PERFORM devolver_cortesia(p_cita);
  RETURN 'hecho';
END $$;

CREATE OR REPLACE FUNCTION sellar(p_cita uuid)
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
    AND NOT EXISTS (SELECT 1 FROM premio p WHERE p.cita_id = c.id AND p.tipo = 'fidelidad')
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

CREATE OR REPLACE FUNCTION aplicar_premio(p_cita uuid)
RETURNS text LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE v record; p record; s record; rebaja bigint;
BEGIN
  SELECT cliente_id, barbero_id, estado INTO v FROM cita
  WHERE id = p_cita AND barberia_id = ctx_barberia() FOR UPDATE;
  IF NOT FOUND OR NOT ctx_atiende(v.barbero_id) THEN RETURN 'no_existe'; END IF;
  IF EXISTS (SELECT 1 FROM premio WHERE cita_id = p_cita AND tipo = 'fidelidad') THEN
    RETURN 'hecho';
  END IF;
  IF EXISTS (SELECT 1 FROM premio
             WHERE cita_id = p_cita AND tipo = 'cumpleanos' AND descuento IS NOT NULL) THEN
    RETURN 'sin_premio';
  END IF;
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

DROP FUNCTION fidelidad_de_cita(uuid);
CREATE FUNCTION fidelidad_de_cita(p_cita uuid)
RETURNS TABLE (activo boolean, sellos int, cortes smallint, premio smallint,
               aplicado smallint, valor bigint, participa boolean, ganado smallint,
               cumple_descuento smallint, cumple_texto text, cumple_aplicado boolean,
               cumple_valor bigint)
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
            WHERE cs.cita_id = c.id),
    (SELECT pr.descuento FROM sello s JOIN premio pr ON pr.id = s.premio_id
     WHERE s.cita_id = c.id AND pr.cita_id IS NULL),
    k.descuento, k.texto, k.aplicado, k.valor
  FROM cita c
  JOIN barberia n ON n.id = c.barberia_id
  CROSS JOIN LATERAL (SELECT tarjeta_vencida(c.cliente_id, now(), c.id) AS vencida) v
  LEFT JOIN programa_fidelidad f ON f.barberia_id = c.barberia_id
  LEFT JOIN premio u ON u.cita_id = c.id AND u.tipo = 'fidelidad'
  LEFT JOIN LATERAL (
    SELECT pr.descuento, pr.texto, true AS aplicado, pr.valor FROM premio pr
    WHERE pr.cita_id = c.id AND pr.tipo = 'cumpleanos'
    UNION ALL
    SELECT f.cumple_descuento, f.cumple_texto, false, NULL::bigint
    FROM cliente cl
    CROSS JOIN LATERAL (SELECT cumple_ano(cl.cumple_dia, cl.cumple_mes,
      (cl.cumple_en AT TIME ZONE n.zona_horaria)::date,
      (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date) AS anio) y
    WHERE cl.id = c.cliente_id AND f.cumple_activo AND y.anio IS NOT NULL
      AND c.estado NOT IN ('cancelada', 'no_asistio')
      AND NOT EXISTS (SELECT 1 FROM premio p WHERE p.cliente_id = cl.id
                      AND p.tipo = 'cumpleanos' AND p.anio = y.anio)
    LIMIT 1) k ON true
  WHERE c.id = p_cita AND c.barberia_id = ctx_barberia() AND ctx_atiende(c.barbero_id);
$$;

DROP FUNCTION premios_de(uuid);
CREATE FUNCTION premios_de(p_cliente uuid)
RETURNS TABLE (descuento smallint, texto text, cumple boolean, ganado date, usado date)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT p.descuento, p.texto, p.tipo = 'cumpleanos',
         (p.creado_en AT TIME ZONE n.zona_horaria)::date,
         (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date
  FROM premio p
  JOIN barberia n ON n.id = p.barberia_id
  LEFT JOIN cita c ON c.id = p.cita_id
  WHERE p.cliente_id = p_cliente AND p.barberia_id = ctx_barberia() AND ctx_dueno()
    AND (p.cita_id IS NOT NULL OR NOT tarjeta_vencida(p_cliente, now(), NULL))
  ORDER BY p.creado_en DESC, p.id;
$$;

CREATE FUNCTION cumpleanos_de_semana()
RETURNS TABLE (id uuid, nombre text, apellido text, celular text, hasta date,
               descuento smallint, texto text, entregada boolean)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT cl.id, cl.nombre, cl.apellido, cl.celular,
         fecha_cumple(cl.cumple_dia, cl.cumple_mes, y.anio) + 3,
         f.cumple_descuento, f.cumple_texto,
         EXISTS (SELECT 1 FROM premio p WHERE p.cliente_id = cl.id
                 AND p.tipo = 'cumpleanos' AND p.anio = y.anio)
  FROM cliente cl
  JOIN barberia n ON n.id = cl.barberia_id
  JOIN programa_fidelidad f ON f.barberia_id = cl.barberia_id AND f.cumple_activo
  CROSS JOIN LATERAL (SELECT cumple_ano(cl.cumple_dia, cl.cumple_mes,
    (cl.cumple_en AT TIME ZONE n.zona_horaria)::date,
    (now() AT TIME ZONE n.zona_horaria)::date) AS anio) y
  WHERE cl.barberia_id = ctx_barberia() AND ctx_dueno() AND y.anio IS NOT NULL
  ORDER BY 5, cl.nombre;
$$;

REVOKE ALL ON FUNCTION anotar_cumple(uuid, smallint, smallint),
  guardar_cumple(uuid, smallint, smallint), devolver_cortesia(uuid), aplicar_cortesia(uuid),
  quitar_cortesia(uuid), fidelidad_de_cita(uuid), premios_de(uuid), cumpleanos_de_semana()
  FROM PUBLIC;
GRANT EXECUTE ON FUNCTION anotar_cumple(uuid, smallint, smallint) TO parce_publico;
GRANT EXECUTE ON FUNCTION guardar_cumple(uuid, smallint, smallint), aplicar_cortesia(uuid),
  quitar_cortesia(uuid), fidelidad_de_cita(uuid), premios_de(uuid), cumpleanos_de_semana()
  TO parce_app;
