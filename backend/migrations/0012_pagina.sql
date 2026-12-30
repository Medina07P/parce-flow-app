-- La página de la barbería (spec 13).
ALTER TABLE barberia
  ADD COLUMN logo text,
  ADD COLUMN portada text,
  ADD COLUMN descripcion text NOT NULL DEFAULT '' CHECK (char_length(descripcion) <= 200),
  ADD COLUMN direccion text NOT NULL DEFAULT '' CHECK (char_length(direccion) <= 120),
  ADD COLUMN mapa text CHECK (char_length(mapa) <= 300),
  ADD COLUMN instagram text CHECK (char_length(instagram) <= 200),
  ADD COLUMN tiktok text CHECK (char_length(tiktok) <= 200),
  ADD COLUMN youtube text CHECK (char_length(youtube) <= 200),
  ADD COLUMN facebook text CHECK (char_length(facebook) <= 200),
  ADD COLUMN paleta text NOT NULL DEFAULT 'chiva' CHECK (paleta IN
    ('chiva', 'cafetal', 'guayacan', 'caribe', 'mora', 'corozo', 'orquidea', 'carbon'));

GRANT UPDATE (logo, portada, descripcion, direccion, mapa, instagram, tiktok, youtube,
              facebook, paleta) ON barberia TO parce_app;
GRANT SELECT (logo, portada, descripcion, direccion, mapa, instagram, tiktok, youtube,
              facebook, paleta) ON barberia TO parce_publico;
