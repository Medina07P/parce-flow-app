-- El cumpleaños desde la cuenta del cliente (spec 25).
ALTER TABLE cuenta_cliente
  ADD COLUMN cumple_dia smallint,
  ADD COLUMN cumple_mes smallint,
  ADD COLUMN cumple_en timestamptz,
  ADD CONSTRAINT cuenta_cumple CHECK (
    num_nonnulls(cumple_dia, cumple_mes, cumple_en) IN (0, 3)
    AND (cumple_dia IS NULL OR (cumple_mes BETWEEN 1 AND 12 AND cumple_dia BETWEEN 1 AND
      (ARRAY[31,29,31,30,31,30,31,31,30,31,30,31])[cumple_mes])));
GRANT UPDATE (cumple_dia, cumple_mes, cumple_en) ON cuenta_cliente TO parce_publico;

-- A las fichas de las citas guardadas en la cuenta de la sesión, en la barbería del contexto.
-- Nunca reemplaza una fecha.
CREATE FUNCTION copiar_cumple_cuenta()
RETURNS void LANGUAGE sql SECURITY DEFINER SET search_path = public, pg_temp AS $$
  UPDATE cliente cl SET cumple_dia = cu.cumple_dia, cumple_mes = cu.cumple_mes,
    cumple_en = cu.cumple_en
  FROM cuenta_cliente cu
  JOIN cuenta_cita cc ON cc.cuenta_id = cu.id
  JOIN cita c ON c.id = cc.cita_id AND c.anonimizada_en IS NULL
  JOIN programa_fidelidad f ON f.barberia_id = c.barberia_id AND f.cumple_activo
  WHERE cu.firebase_uid = ctx_uid() AND cu.cumple_dia IS NOT NULL
    AND c.barberia_id = ctx_barberia()
    AND cl.id = c.cliente_id AND cl.barberia_id = ctx_barberia()
    AND cl.cumple_dia IS NULL;
$$;
REVOKE ALL ON FUNCTION copiar_cumple_cuenta() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION copiar_cumple_cuenta() TO parce_publico;
