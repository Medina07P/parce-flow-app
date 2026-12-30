-- El color de fondo propio de las páginas del cliente (spec 15). Nulo: claro y oscuro.
ALTER TABLE barberia ADD COLUMN fondo text CHECK (fondo ~ '^#[0-9a-f]{6}$');
GRANT UPDATE (fondo) ON barberia TO parce_app;
GRANT SELECT (fondo) ON barberia TO parce_publico;
