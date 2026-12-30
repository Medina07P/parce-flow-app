-- Portafolio del barbero (spec 12a, §3 y §4).
CREATE TABLE publicacion (
  id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id uuid NOT NULL REFERENCES barberia (id),
  barbero_id  uuid NOT NULL,
  tipo        text NOT NULL CHECK (tipo IN ('foto', 'video')),
  red         text CHECK (red IN ('youtube', 'tiktok', 'instagram')),
  enlace      text CHECK (char_length(enlace) <= 200),
  portada     text NOT NULL,
  texto       text NOT NULL DEFAULT '' CHECK (char_length(texto) <= 80),
  creado_en   timestamptz NOT NULL DEFAULT now(),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  CHECK ((tipo = 'foto') = (red IS NULL) AND (tipo = 'foto') = (enlace IS NULL))
);
CREATE INDEX publicacion_barbero ON publicacion (barberia_id, barbero_id, creado_en DESC);

-- Quién confirmó tener permiso de las personas que aparecen, y cuándo.
CREATE TABLE permiso_imagen (
  barberia_id   uuid NOT NULL REFERENCES barberia (id),
  usuario_id    uuid NOT NULL REFERENCES usuario (id),
  confirmado_en timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (barberia_id, usuario_id)
);

CREATE FUNCTION maneja_barbero(barbero uuid) RETURNS boolean LANGUAGE sql STABLE
  RETURN ctx_dueno() OR EXISTS (
    SELECT 1 FROM barbero b JOIN membresia m ON m.id = b.membresia_id
    WHERE b.id = barbero AND m.usuario_id = ctx_usuario());

ALTER TABLE publicacion ENABLE ROW LEVEL SECURITY;
ALTER TABLE permiso_imagen ENABLE ROW LEVEL SECURITY;

CREATE POLICY publicacion_ver ON publicacion FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia() AND maneja_barbero(barbero_id));
CREATE POLICY publicacion_crear ON publicacion FOR INSERT TO parce_app
  WITH CHECK (barberia_id = ctx_barberia() AND maneja_barbero(barbero_id));
CREATE POLICY publicacion_quitar ON publicacion FOR DELETE TO parce_app
  USING (barberia_id = ctx_barberia() AND maneja_barbero(barbero_id));
CREATE POLICY publico_ver ON publicacion FOR SELECT TO parce_publico
  USING (barberia_id = ctx_barberia());

CREATE POLICY permiso_imagen_ver ON permiso_imagen FOR SELECT TO parce_app
  USING (barberia_id = ctx_barberia() AND usuario_id = ctx_usuario());
CREATE POLICY permiso_imagen_crear ON permiso_imagen FOR INSERT TO parce_app
  WITH CHECK (barberia_id = ctx_barberia() AND usuario_id = ctx_usuario());

GRANT SELECT, INSERT, DELETE ON publicacion TO parce_app;
GRANT SELECT, INSERT ON permiso_imagen TO parce_app;
GRANT SELECT (id, barberia_id, barbero_id, tipo, red, enlace, portada, texto, creado_en)
  ON publicacion TO parce_publico;
