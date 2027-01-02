-- Fallos del navegador (spec 28). Sin usuario, barbería ni IP.
CREATE TABLE error_navegador (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  mensaje     text NOT NULL CHECK (char_length(mensaje) BETWEEN 1 AND 300),
  traza       text NOT NULL CHECK (char_length(traza) <= 2000),
  pantalla    text NOT NULL CHECK (char_length(pantalla) <= 100),
  version     text NOT NULL CHECK (char_length(version) <= 40),
  equipo      text NOT NULL CHECK (char_length(equipo) <= 40),
  veces       integer NOT NULL DEFAULT 1,
  primera     timestamptz NOT NULL DEFAULT now(),
  ultima      timestamptz NOT NULL DEFAULT now(),
  resuelto_en timestamptz,
  avisado_en  timestamptz,
  UNIQUE (mensaje, pantalla, version)
);
ALTER TABLE error_navegador ENABLE ROW LEVEL SECURITY;
CREATE POLICY superadmin ON error_navegador TO parce_app
  USING (ctx_superadmin()) WITH CHECK (ctx_superadmin());
GRANT SELECT, UPDATE (resuelto_en) ON error_navegador TO parce_app;

-- Agrupa, aplica los topes y dice si toca avisar.
CREATE FUNCTION anotar_error(
  p_mensaje text, p_traza text, p_pantalla text, p_version text, p_equipo text)
RETURNS boolean LANGUAGE plpgsql SECURITY DEFINER SET search_path = public, pg_temp AS $$
DECLARE fila error_navegador%ROWTYPE;
BEGIN
  -- De uno en uno: así los topes y el «uno por hora» no se cruzan.
  PERFORM pg_advisory_xact_lock(hashtextextended('error_navegador', 0));
  DELETE FROM error_navegador WHERE ultima < now() - interval '30 days';
  SELECT * INTO fila FROM error_navegador
  WHERE mensaje = p_mensaje AND pantalla = p_pantalla AND version = p_version;
  IF FOUND AND fila.resuelto_en IS NULL THEN
    UPDATE error_navegador SET veces = veces + 1, ultima = now(), equipo = p_equipo,
      traza = p_traza WHERE id = fila.id;
    RETURN false;
  END IF;
  IF (SELECT count(*) FROM error_navegador WHERE resuelto_en IS NULL) >= 200 THEN
    RETURN false;
  END IF;
  -- Uno resuelto que vuelve reaparece como nuevo.
  INSERT INTO error_navegador (mensaje, traza, pantalla, version, equipo)
  VALUES (p_mensaje, p_traza, p_pantalla, p_version, p_equipo)
  ON CONFLICT (mensaje, pantalla, version) DO UPDATE SET veces = 1, primera = now(),
    ultima = now(), resuelto_en = NULL, traza = excluded.traza, equipo = excluded.equipo
  RETURNING * INTO fila;
  IF EXISTS (SELECT 1 FROM error_navegador WHERE avisado_en > now() - interval '1 hour') THEN
    RETURN false;
  END IF;
  UPDATE error_navegador SET avisado_en = now() WHERE id = fila.id;
  RETURN true;
END $$;

CREATE FUNCTION dispositivos_de_admin() RETURNS TABLE (token text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT a.token FROM aviso_admin a
  JOIN usuario u ON u.id = a.usuario_id AND u.es_superadmin
  ORDER BY a.creada_en, a.token;
$$;

REVOKE ALL ON FUNCTION anotar_error(text, text, text, text, text), dispositivos_de_admin()
  FROM PUBLIC;
GRANT EXECUTE ON FUNCTION anotar_error(text, text, text, text, text) TO parce_publico;
GRANT EXECUTE ON FUNCTION dispositivos_de_admin() TO parce_app;
