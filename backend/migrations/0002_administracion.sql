CREATE TABLE sede (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  nombre      text NOT NULL
);
CREATE INDEX sede_barberia ON sede (barberia_id);
INSERT INTO sede (barberia_id, nombre) SELECT id, 'Principal' FROM barberia;

-- Solo se agregan. `clave` evita registrar dos veces el mismo envío.
CREATE TABLE pago (
  id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id    uuid NOT NULL REFERENCES barberia (id),
  clave          uuid NOT NULL,
  fecha          date NOT NULL,
  valor          bigint NOT NULL CHECK (valor > 0),
  moneda         text NOT NULL,
  medio          text NOT NULL CHECK (medio IN ('nequi', 'transferencia', 'efectivo', 'otro')),
  paga_hasta     date NOT NULL,
  registrado_por uuid NOT NULL REFERENCES usuario (id),
  creado_en      timestamptz NOT NULL DEFAULT now(),
  UNIQUE (barberia_id, clave)
);

ALTER TABLE sede ENABLE ROW LEVEL SECURITY;
ALTER TABLE pago ENABLE ROW LEVEL SECURITY;

CREATE POLICY barberia_crear ON barberia FOR INSERT WITH CHECK (ctx_superadmin());
CREATE POLICY barberia_cambiar ON barberia FOR UPDATE
  USING (ctx_superadmin()) WITH CHECK (ctx_superadmin());

CREATE POLICY membresia_crear ON membresia FOR INSERT WITH CHECK (ctx_superadmin());
CREATE POLICY membresia_quitar ON membresia FOR DELETE USING (ctx_superadmin());

CREATE POLICY sede_admin ON sede USING (ctx_superadmin()) WITH CHECK (ctx_superadmin());
CREATE POLICY pago_admin ON pago USING (ctx_superadmin()) WITH CHECK (ctx_superadmin());

GRANT INSERT, UPDATE (paga_hasta, suspendida_en) ON barberia TO parce_app;
GRANT INSERT, DELETE ON membresia TO parce_app;
GRANT SELECT, INSERT ON sede TO parce_app;
GRANT SELECT, INSERT ON pago TO parce_app;
