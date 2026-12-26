ALTER TABLE barberia
  ADD COLUMN whatsapp text CHECK (whatsapp ~ '^[0-9]{10,15}$'),
  ADD COLUMN intervalo_min smallint NOT NULL DEFAULT 30 CHECK (intervalo_min BETWEEN 10 AND 120),
  ADD COLUMN confirma_sola boolean NOT NULL DEFAULT true,
  ADD COLUMN plazo_cancelacion_h smallint NOT NULL DEFAULT 2
    CHECK (plazo_cancelacion_h BETWEEN 0 AND 48);

ALTER TABLE sede ADD UNIQUE (id, barberia_id);
ALTER TABLE membresia ADD UNIQUE (id, barberia_id);

CREATE TABLE servicio (
  id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id  uuid NOT NULL REFERENCES barberia (id),
  nombre       text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  duracion_min smallint NOT NULL CHECK (duracion_min BETWEEN 5 AND 480 AND duracion_min % 5 = 0),
  precio       bigint NOT NULL CHECK (precio >= 0),
  visible      boolean NOT NULL DEFAULT true,
  activo       boolean NOT NULL DEFAULT true,
  creado_en    timestamptz NOT NULL DEFAULT now(),
  UNIQUE (id, barberia_id)
);
CREATE INDEX servicio_barberia ON servicio (barberia_id);

CREATE TABLE barbero (
  id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id  uuid NOT NULL REFERENCES barberia (id),
  sede_id      uuid NOT NULL,
  membresia_id uuid UNIQUE,
  nombre       text NOT NULL CHECK (char_length(nombre) BETWEEN 1 AND 80),
  color        smallint NOT NULL CHECK (color BETWEEN 0 AND 7),
  descripcion  text NOT NULL DEFAULT '' CHECK (char_length(descripcion) <= 160),
  foto         text,
  activo       boolean NOT NULL DEFAULT true,
  creado_en    timestamptz NOT NULL DEFAULT now(),
  UNIQUE (id, barberia_id),
  FOREIGN KEY (sede_id, barberia_id) REFERENCES sede (id, barberia_id),
  FOREIGN KEY (membresia_id, barberia_id) REFERENCES membresia (id, barberia_id)
    ON DELETE SET NULL (membresia_id)
);
CREATE INDEX barbero_barberia ON barbero (barberia_id);

CREATE TABLE barbero_servicio (
  barberia_id uuid NOT NULL,
  barbero_id  uuid NOT NULL,
  servicio_id uuid NOT NULL,
  PRIMARY KEY (barbero_id, servicio_id),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  FOREIGN KEY (servicio_id, barberia_id) REFERENCES servicio (id, barberia_id)
);

CREATE FUNCTION ctx_dueno() RETURNS boolean LANGUAGE sql STABLE
  RETURN coalesce(current_setting('app.dueno', true) = 'si', false);

ALTER TABLE servicio ENABLE ROW LEVEL SECURITY;
ALTER TABLE barbero ENABLE ROW LEVEL SECURITY;
ALTER TABLE barbero_servicio ENABLE ROW LEVEL SECURITY;

CREATE POLICY servicio_ver ON servicio FOR SELECT USING (barberia_id = ctx_barberia());
CREATE POLICY servicio_crear ON servicio FOR INSERT
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY servicio_cambiar ON servicio FOR UPDATE
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());

CREATE POLICY barbero_ver ON barbero FOR SELECT USING (barberia_id = ctx_barberia());
CREATE POLICY barbero_crear ON barbero FOR INSERT
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY barbero_cambiar ON barbero FOR UPDATE
  USING (barberia_id = ctx_barberia() AND (ctx_dueno() OR EXISTS (
    SELECT 1 FROM membresia m WHERE m.id = barbero.membresia_id AND m.usuario_id = ctx_usuario())))
  WITH CHECK (barberia_id = ctx_barberia());

CREATE POLICY barbero_servicio_ver ON barbero_servicio FOR SELECT
  USING (barberia_id = ctx_barberia());
CREATE POLICY barbero_servicio_dueno ON barbero_servicio
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());

CREATE POLICY sede_ver ON sede FOR SELECT USING (barberia_id = ctx_barberia());

CREATE POLICY membresia_dueno_ver ON membresia FOR SELECT
  USING (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY membresia_dueno_crear ON membresia FOR INSERT
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno() AND rol = 'barbero');
CREATE POLICY membresia_dueno_quitar ON membresia FOR DELETE
  USING (barberia_id = ctx_barberia() AND ctx_dueno() AND rol = 'barbero');

CREATE POLICY barberia_ajustes ON barberia FOR UPDATE
  USING (id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (id = ctx_barberia() AND ctx_dueno());

GRANT SELECT, INSERT, UPDATE ON servicio, barbero TO parce_app;
GRANT SELECT, INSERT, DELETE ON barbero_servicio TO parce_app;
GRANT UPDATE (nombre, whatsapp, intervalo_min, confirma_sola, plazo_cancelacion_h)
  ON barberia TO parce_app;
