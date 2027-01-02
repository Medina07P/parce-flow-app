-- Enlaces de cualquier sitio (spec 34).
ALTER TABLE publicacion DROP CONSTRAINT publicacion_red_check;
ALTER TABLE publicacion ADD CONSTRAINT publicacion_red_check
  CHECK (red IN ('youtube', 'tiktok', 'instagram', 'facebook', 'drive', 'web'));
ALTER TABLE publicacion DROP CONSTRAINT publicacion_enlace_check;
ALTER TABLE publicacion ADD CONSTRAINT publicacion_enlace_check
  CHECK (char_length(enlace) <= 500);
ALTER TABLE publicacion ADD COLUMN reproductor text CHECK (char_length(reproductor) <= 1000);
ALTER TABLE publicacion ADD COLUMN es_archivo boolean NOT NULL DEFAULT false;
GRANT SELECT (reproductor, es_archivo) ON publicacion TO parce_publico;
