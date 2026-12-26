ALTER TABLE membresia
  ADD COLUMN puede_confirmar boolean NOT NULL DEFAULT false,
  ADD COLUMN puede_ver_celular boolean NOT NULL DEFAULT false;
GRANT UPDATE (puede_confirmar, puede_ver_celular) ON membresia TO parce_app;
CREATE POLICY membresia_dueno_permisos ON membresia FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_dueno() AND rol = 'barbero')
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno() AND rol = 'barbero');

-- Identificador que no se adivina para la señal de cambios (ADR 009).
ALTER TABLE barberia ADD COLUMN senal uuid NOT NULL DEFAULT gen_random_uuid();
GRANT SELECT (senal) ON barberia TO parce_publico;

ALTER TABLE cita ADD COLUMN cancelada_por text CHECK (cancelada_por IN ('dueno', 'barbero'));

-- El barbero solo alcanza lo suyo, aunque la API se equivoque.
CREATE FUNCTION ctx_atiende(barbero uuid) RETURNS boolean LANGUAGE sql STABLE
  RETURN ctx_dueno() OR EXISTS (
    SELECT 1 FROM barbero b JOIN membresia m ON m.id = b.membresia_id
    WHERE b.id = barbero AND m.usuario_id = ctx_usuario());

GRANT SELECT, UPDATE (estado, cancelada_por) ON cita TO parce_app;
GRANT SELECT ON cliente TO parce_app;
CREATE POLICY equipo_ver ON cita FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id));
CREATE POLICY equipo_cambiar ON cita FOR UPDATE TO parce_app
  USING (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id))
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_atiende(barbero_id));
-- La subconsulta pasa por la política de `cita`: el barbero solo ve a sus clientes.
CREATE POLICY equipo_ver ON cliente FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia()
    AND (ctx_dueno() OR EXISTS (SELECT 1 FROM cita c WHERE c.cliente_id = cliente.id)));

-- Cada cambio enviado desde un dispositivo se aplica una sola vez (spec 07e).
CREATE TABLE operacion (
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  clave       uuid NOT NULL,
  creada_en   timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (barberia_id, clave)
);
ALTER TABLE operacion ENABLE ROW LEVEL SECURITY;
GRANT SELECT, INSERT ON operacion TO parce_app;
CREATE POLICY equipo ON operacion TO parce_app
  USING (barberia_id = ctx_barberia()) WITH CHECK (barberia_id = ctx_barberia());
