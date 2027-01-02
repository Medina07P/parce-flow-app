-- Facebook y Drive en el portafolio (spec 33). Solo amplía: la API anterior sigue sirviendo.
ALTER TABLE publicacion DROP CONSTRAINT publicacion_red_check;
ALTER TABLE publicacion ADD CONSTRAINT publicacion_red_check
  CHECK (red IN ('youtube', 'tiktok', 'instagram', 'facebook', 'drive'));
