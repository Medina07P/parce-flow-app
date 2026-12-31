-- Foto de perfil y «Mi corte» (spec 19).
ALTER TABLE cuenta_cliente
  ADD COLUMN corte_nota text NOT NULL DEFAULT '' CHECK (char_length(corte_nota) <= 200),
  ADD COLUMN mostrar boolean NOT NULL DEFAULT true;
GRANT UPDATE (corte_nota, mostrar) ON cuenta_cliente TO parce_publico;

CREATE TABLE cuenta_foto (
  id        uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  cuenta_id uuid NOT NULL REFERENCES cuenta_cliente (id) ON DELETE CASCADE,
  tipo      text NOT NULL CHECK (tipo IN ('perfil', 'corte')),
  archivo   text NOT NULL,
  creada_en timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX cuenta_foto_cuenta ON cuenta_foto (cuenta_id);
CREATE UNIQUE INDEX cuenta_foto_perfil ON cuenta_foto (cuenta_id) WHERE tipo = 'perfil';
ALTER TABLE cuenta_foto ENABLE ROW LEVEL SECURITY;
GRANT SELECT, DELETE, INSERT (cuenta_id, tipo, archivo) ON cuenta_foto TO parce_publico;
CREATE POLICY propia ON cuenta_foto TO parce_publico
  USING (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid()))
  WITH CHECK (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid()));

-- La barbería no tiene permisos sobre las tablas de cuentas: lee solo por estas funciones.
CREATE FUNCTION cuenta_de_cita(p_cita uuid) RETURNS uuid
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT cc.cuenta_id FROM cuenta_cita cc
  JOIN cuenta_cliente cu ON cu.id = cc.cuenta_id AND cu.mostrar
  JOIN cita c ON c.id = cc.cita_id
  JOIN barberia n ON n.id = c.barberia_id
  WHERE c.id = p_cita AND c.barberia_id = ctx_barberia() AND ctx_atiende(c.barbero_id)
    AND c.estado <> 'cancelada'
    AND (lower(c.periodo) AT TIME ZONE n.zona_horaria)::date
      >= (now() AT TIME ZONE n.zona_horaria)::date
$$;

CREATE FUNCTION corte_de_cita(p_cita uuid) RETURNS TABLE (nota text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT corte_nota FROM cuenta_cliente WHERE id = cuenta_de_cita(p_cita)
$$;

CREATE FUNCTION fotos_de_cita(p_cita uuid) RETURNS TABLE (id uuid, tipo text, archivo text)
LANGUAGE sql STABLE SECURITY DEFINER SET search_path = public, pg_temp AS $$
  SELECT f.id, f.tipo, f.archivo FROM cuenta_foto f
  WHERE f.cuenta_id = cuenta_de_cita(p_cita) ORDER BY f.creada_en, f.id
$$;

REVOKE ALL ON FUNCTION cuenta_de_cita(uuid), corte_de_cita(uuid), fotos_de_cita(uuid)
  FROM PUBLIC;
GRANT EXECUTE ON FUNCTION corte_de_cita(uuid), fotos_de_cita(uuid) TO parce_app;
