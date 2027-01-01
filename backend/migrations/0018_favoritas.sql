-- Barberías favoritas de una cuenta de cliente (spec 16, tanda 2).
CREATE TABLE cuenta_favorita (
  cuenta_id   uuid NOT NULL REFERENCES cuenta_cliente (id) ON DELETE CASCADE,
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  creada_en   timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (cuenta_id, barberia_id)
);
ALTER TABLE cuenta_favorita ENABLE ROW LEVEL SECURITY;
GRANT SELECT, DELETE, INSERT (cuenta_id, barberia_id) ON cuenta_favorita TO parce_publico;

-- Solo lo propio, y solo una barbería donde tiene una cita guardada.
CREATE POLICY propia ON cuenta_favorita TO parce_publico
  USING (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid()))
  WITH CHECK (cuenta_id IN (SELECT id FROM cuenta_cliente WHERE firebase_uid = ctx_uid())
    AND EXISTS (SELECT 1 FROM cuenta_cita cc
      WHERE cc.cuenta_id = cuenta_favorita.cuenta_id
        AND cc.barberia_id = cuenta_favorita.barberia_id));
