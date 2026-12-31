-- Solo para desarrollo y CI. En producción las contraseñas son otras.
CREATE ROLE parce_owner LOGIN CREATEDB PASSWORD 'parce_owner_local';
CREATE ROLE parce_app LOGIN PASSWORD 'parce_app_local';
CREATE ROLE parce_publico LOGIN PASSWORD 'parce_publico_local';
CREATE DATABASE parce_dev OWNER parce_owner;
