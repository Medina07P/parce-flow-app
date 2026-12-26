-- Datos de la prueba de extremo a extremo. Se puede correr varias veces.
INSERT INTO barberia (id, slug, nombre, zona_horaria, moneda, paga_hasta, whatsapp,
                      anticipacion_min)
VALUES ('00000000-0000-4000-8000-000000000001', 'e2e', 'El Corte', 'America/Bogota', 'COP',
        current_date + 3650, '3000000000', 0)
ON CONFLICT DO NOTHING;

INSERT INTO sede (id, barberia_id, nombre)
VALUES ('00000000-0000-4000-8000-000000000002', '00000000-0000-4000-8000-000000000001',
        'Principal')
ON CONFLICT DO NOTHING;

INSERT INTO servicio (id, barberia_id, nombre, duracion_min, precio)
VALUES ('00000000-0000-4000-8000-000000000003', '00000000-0000-4000-8000-000000000001',
        'Corte', 30, 20000),
       ('00000000-0000-4000-8000-000000000004', '00000000-0000-4000-8000-000000000001',
        'Corte y barba', 50, 30000)
ON CONFLICT DO NOTHING;

INSERT INTO barbero (id, barberia_id, sede_id, nombre, color, descripcion)
VALUES ('00000000-0000-4000-8000-000000000005', '00000000-0000-4000-8000-000000000001',
        '00000000-0000-4000-8000-000000000002', 'Santiago', 0, 'Degradados y diseños.'),
       ('00000000-0000-4000-8000-000000000006', '00000000-0000-4000-8000-000000000001',
        '00000000-0000-4000-8000-000000000002', 'Mateo', 6, 'Corte clásico con tijera.')
ON CONFLICT DO NOTHING;

INSERT INTO barbero_servicio (barberia_id, barbero_id, servicio_id)
SELECT b.barberia_id, b.id, s.id
FROM barbero b JOIN servicio s USING (barberia_id)
WHERE b.barberia_id = '00000000-0000-4000-8000-000000000001'
ON CONFLICT DO NOTHING;

INSERT INTO jornada (barberia_id, barbero_id, dia, entrada, salida)
SELECT b.barberia_id, b.id, d, 540, 1140
FROM barbero b, generate_series(0, 6) d
WHERE b.barberia_id = '00000000-0000-4000-8000-000000000001'
ON CONFLICT DO NOTHING;
