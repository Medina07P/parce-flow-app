CREATE EXTENSION IF NOT EXISTS btree_gist;

-- Las políticas anteriores eran para todos los roles y algunas consultan `membresia`.
DO $$
DECLARE p record;
BEGIN
  FOR p IN SELECT tablename, policyname FROM pg_policies WHERE schemaname = 'public' LOOP
    EXECUTE format('ALTER POLICY %I ON %I TO parce_app', p.policyname, p.tablename);
  END LOOP;
END $$;

ALTER TABLE barberia ADD COLUMN anticipacion_min smallint NOT NULL DEFAULT 30
  CHECK (anticipacion_min BETWEEN 0 AND 1440);
GRANT UPDATE (anticipacion_min) ON barberia TO parce_app;

CREATE TABLE cliente (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  nombre      text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  apellido    text NOT NULL CHECK (char_length(apellido) BETWEEN 1 AND 80),
  celular     text NOT NULL CHECK (celular ~ '^\+[1-9][0-9]{7,14}$'),
  creado_en   timestamptz NOT NULL DEFAULT now(),
  UNIQUE (barberia_id, celular),
  UNIQUE (id, barberia_id)
);

CREATE TABLE cita (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id   uuid NOT NULL REFERENCES barberia (id),
  barbero_id    uuid NOT NULL,
  servicio_id   uuid NOT NULL,
  cliente_id    uuid NOT NULL,
  periodo       tstzrange NOT NULL CHECK (NOT isempty(periodo)),
  estado        text NOT NULL
    CHECK (estado IN ('reservada', 'confirmada', 'completada', 'no_asistio', 'cancelada')),
  precio        bigint NOT NULL CHECK (precio >= 0),
  duracion_min  smallint NOT NULL CHECK (duracion_min BETWEEN 5 AND 480),
  nombre        text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  apellido      text NOT NULL CHECK (char_length(apellido) BETWEEN 1 AND 80),
  nota          text NOT NULL DEFAULT '' CHECK (char_length(nota) <= 200),
  clave         uuid NOT NULL,
  autorizada_en timestamptz NOT NULL DEFAULT now(),
  autorizacion_version text NOT NULL,
  creada_en     timestamptz NOT NULL DEFAULT now(),
  UNIQUE (barberia_id, clave),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  FOREIGN KEY (servicio_id, barberia_id) REFERENCES servicio (id, barberia_id),
  FOREIGN KEY (cliente_id, barberia_id) REFERENCES cliente (id, barberia_id),
  CONSTRAINT cita_sin_cruce EXCLUDE USING gist (barbero_id WITH =, periodo WITH &&)
    WHERE (estado <> 'cancelada')
);
CREATE INDEX cita_dia ON cita USING gist (barberia_id, periodo);
CREATE INDEX cita_cliente ON cita (cliente_id);

ALTER TABLE cliente ENABLE ROW LEVEL SECURITY;
ALTER TABLE cita ENABLE ROW LEVEL SECURITY;

GRANT USAGE ON SCHEMA public TO parce_publico;
GRANT SELECT (id, slug, nombre, zona_horaria, moneda, paga_hasta, suspendida_en, whatsapp,
              intervalo_min, confirma_sola, anticipacion_min) ON barberia TO parce_publico;
GRANT SELECT (id, barberia_id, nombre, duracion_min, precio, visible, activo, creado_en)
  ON servicio TO parce_publico;
GRANT SELECT (id, barberia_id, nombre, color, descripcion, foto, activo, creado_en)
  ON barbero TO parce_publico;
GRANT SELECT ON barbero_servicio, jornada TO parce_publico;
GRANT SELECT (barberia_id, barbero_id, desde, hasta, hora_desde, hora_hasta, estado)
  ON permiso TO parce_publico;
GRANT SELECT (id, barberia_id, celular), INSERT ON cliente TO parce_publico;
GRANT SELECT (id, barberia_id, barbero_id, servicio_id, cliente_id, periodo, estado, precio,
              duracion_min, clave, creada_en), INSERT ON cita TO parce_publico;
GRANT INSERT ON auditoria TO parce_publico;

CREATE POLICY publico_ver ON barberia FOR SELECT TO parce_publico
  USING (slug = current_setting('app.slug', true) OR id = ctx_barberia());
CREATE POLICY publico_ver ON servicio FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON barbero FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON barbero_servicio FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON jornada FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON permiso FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia() AND estado = 'aprobado');
CREATE POLICY publico_ver ON cliente FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_crear ON cliente FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia());
CREATE POLICY publico_ver ON cita FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());
CREATE POLICY publico_crear ON cita FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia() AND estado IN ('reservada', 'confirmada'));
CREATE POLICY publico_auditar ON auditoria FOR INSERT TO parce_publico
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id IS NULL AND accion = 'cita_creada');
