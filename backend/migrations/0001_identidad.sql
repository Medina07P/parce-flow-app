CREATE TABLE usuario (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  correo        text NOT NULL UNIQUE CHECK (correo = lower(correo)),
  firebase_uid  text,
  nombre        text NOT NULL DEFAULT '',
  es_superadmin boolean NOT NULL DEFAULT false,
  creado_en     timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE barberia (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  slug          text NOT NULL UNIQUE,
  nombre        text NOT NULL,
  zona_horaria  text NOT NULL,
  moneda        text NOT NULL,
  paga_hasta    date NOT NULL,
  suspendida_en timestamptz,
  creada_en     timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE membresia (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  correo      text NOT NULL CHECK (correo = lower(correo)),
  usuario_id  uuid REFERENCES usuario (id),
  rol         text NOT NULL CHECK (rol IN ('dueno', 'barbero')),
  creada_en   timestamptz NOT NULL DEFAULT now(),
  UNIQUE (barberia_id, correo)
);
CREATE INDEX membresia_usuario ON membresia (usuario_id);
CREATE INDEX membresia_correo ON membresia (correo);

CREATE TABLE auditoria (
  id          bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  barberia_id uuid REFERENCES barberia (id),
  usuario_id  uuid REFERENCES usuario (id),
  accion      text NOT NULL,
  detalle     jsonb NOT NULL DEFAULT '{}',
  creada_en   timestamptz NOT NULL DEFAULT now()
);

-- Contexto que la API fija en cada transacción. Sin contexto no se ve nada.
CREATE FUNCTION ctx_usuario() RETURNS uuid LANGUAGE sql STABLE
  RETURN nullif(current_setting('app.usuario_id', true), '')::uuid;
CREATE FUNCTION ctx_barberia() RETURNS uuid LANGUAGE sql STABLE
  RETURN nullif(current_setting('app.barberia_id', true), '')::uuid;
CREATE FUNCTION ctx_correo() RETURNS text LANGUAGE sql STABLE
  RETURN nullif(current_setting('app.correo', true), '');
CREATE FUNCTION ctx_superadmin() RETURNS boolean LANGUAGE sql STABLE
  RETURN coalesce(current_setting('app.superadmin', true) = 'si', false);

ALTER TABLE usuario ENABLE ROW LEVEL SECURITY;
ALTER TABLE barberia ENABLE ROW LEVEL SECURITY;
ALTER TABLE membresia ENABLE ROW LEVEL SECURITY;
ALTER TABLE auditoria ENABLE ROW LEVEL SECURITY;

CREATE POLICY usuario_propio ON usuario
  USING (id = ctx_usuario() OR correo = ctx_correo() OR ctx_superadmin())
  WITH CHECK (id = ctx_usuario() OR correo = ctx_correo() OR ctx_superadmin());

CREATE POLICY membresia_ver ON membresia FOR SELECT
  USING (usuario_id = ctx_usuario() OR correo = ctx_correo() OR ctx_superadmin());
CREATE POLICY membresia_activar ON membresia FOR UPDATE
  USING (correo = ctx_correo()) WITH CHECK (correo = ctx_correo());

-- Sin membresía no hay acceso, aunque la API pida otra barbería por error.
CREATE POLICY barberia_ver ON barberia FOR SELECT
  USING (
    ctx_superadmin()
    OR (
      (ctx_barberia() IS NULL OR id = ctx_barberia())
      AND EXISTS (
        SELECT 1 FROM membresia m
        WHERE m.barberia_id = barberia.id AND m.usuario_id = ctx_usuario()
      )
    )
  );

CREATE POLICY auditoria_agregar ON auditoria FOR INSERT
  WITH CHECK (usuario_id = ctx_usuario() OR ctx_superadmin());

GRANT USAGE ON SCHEMA public TO parce_app;
-- `es_superadmin` queda fuera: la API no puede otorgarlo.
GRANT SELECT, INSERT (correo, firebase_uid, nombre), UPDATE (firebase_uid, nombre)
  ON usuario TO parce_app;
GRANT SELECT ON barberia TO parce_app;
GRANT SELECT, UPDATE (usuario_id) ON membresia TO parce_app;
GRANT INSERT ON auditoria TO parce_app;
