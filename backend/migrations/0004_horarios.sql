CREATE TABLE jornada (
  barberia_id    uuid NOT NULL,
  barbero_id     uuid NOT NULL,
  dia            smallint NOT NULL CHECK (dia BETWEEN 0 AND 6),
  entrada        smallint NOT NULL CHECK (entrada BETWEEN 0 AND 1439),
  salida         smallint NOT NULL CHECK (salida BETWEEN 0 AND 1439),
  descanso_desde smallint,
  descanso_hasta smallint,
  PRIMARY KEY (barbero_id, dia),
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  CHECK (salida > entrada),
  CHECK ((descanso_desde IS NULL) = (descanso_hasta IS NULL)),
  CHECK (descanso_desde >= entrada AND descanso_hasta <= salida AND descanso_hasta > descanso_desde)
);
CREATE INDEX jornada_barberia ON jornada (barberia_id);

CREATE TABLE permiso (
  id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  barberia_id    uuid NOT NULL REFERENCES barberia (id),
  barbero_id     uuid,
  desde          date NOT NULL,
  hasta          date NOT NULL,
  hora_desde     smallint,
  hora_hasta     smallint,
  motivo         text NOT NULL DEFAULT '' CHECK (char_length(motivo) <= 200),
  estado         text NOT NULL CHECK (estado IN ('pendiente', 'aprobado', 'rechazado', 'anulado')),
  respuesta      text NOT NULL DEFAULT '' CHECK (char_length(respuesta) <= 200),
  solicitado_por uuid NOT NULL REFERENCES usuario (id),
  solicitado_en  timestamptz NOT NULL DEFAULT now(),
  respondido_por uuid REFERENCES usuario (id),
  respondido_en  timestamptz,
  anulado_por    uuid REFERENCES usuario (id),
  anulado_en     timestamptz,
  FOREIGN KEY (barbero_id, barberia_id) REFERENCES barbero (id, barberia_id),
  CHECK (hasta >= desde),
  CHECK ((hora_desde IS NULL) = (hora_hasta IS NULL)),
  CHECK (hora_desde IS NULL OR (desde = hasta AND hora_hasta > hora_desde
         AND hora_desde >= 0 AND hora_hasta <= 1439))
);
CREATE INDEX permiso_barberia ON permiso (barberia_id, desde);

-- La ficha es de quien pregunta. Nulo (toda la barbería) nunca lo es.
CREATE FUNCTION ctx_mi_barbero(ficha uuid) RETURNS boolean LANGUAGE sql STABLE
  RETURN EXISTS (
    SELECT 1 FROM barbero b JOIN membresia m ON m.id = b.membresia_id
    WHERE b.id = ficha AND m.usuario_id = ctx_usuario());

ALTER TABLE jornada ENABLE ROW LEVEL SECURITY;
ALTER TABLE permiso ENABLE ROW LEVEL SECURITY;

CREATE POLICY jornada_ver ON jornada FOR SELECT USING (barberia_id = ctx_barberia());
CREATE POLICY jornada_dueno ON jornada
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());

CREATE POLICY permiso_ver ON permiso FOR SELECT
  USING (barberia_id = ctx_barberia()
         AND (ctx_dueno() OR barbero_id IS NULL OR ctx_mi_barbero(barbero_id)));
CREATE POLICY permiso_dueno ON permiso
  USING (barberia_id = ctx_barberia() AND ctx_dueno())
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_dueno());
CREATE POLICY permiso_pedir ON permiso FOR INSERT
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_mi_barbero(barbero_id)
              AND estado = 'pendiente' AND solicitado_por = ctx_usuario()
              AND respondido_por IS NULL AND anulado_por IS NULL);
CREATE POLICY permiso_retirar ON permiso FOR UPDATE
  USING (barberia_id = ctx_barberia() AND ctx_mi_barbero(barbero_id) AND estado = 'pendiente')
  WITH CHECK (barberia_id = ctx_barberia() AND ctx_mi_barbero(barbero_id) AND estado = 'anulado');

GRANT SELECT, INSERT, DELETE ON jornada TO parce_app;
GRANT SELECT, INSERT ON permiso TO parce_app;
GRANT UPDATE (estado, respuesta, respondido_por, respondido_en, anulado_por, anulado_en)
  ON permiso TO parce_app;
