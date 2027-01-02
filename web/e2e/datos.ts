import type { Page } from '@playwright/test';

/** Datos largos a propósito: es donde se rompen las pantallas. */
const NOMBRE = 'Barbería Los Compadres de Buenaventura';
const PERSONA = 'Maximiliano José Buenaventura-Etxeberria';
const CORREO = 'maximiliano.buenaventura@correo-muy-largo.com';
const HORARIO = [0, 1, 2, 3, 4, 5, 6].map((dia) => ({
  dia,
  entrada: '09:00',
  salida: '19:00',
  descanso_desde: '12:00',
  descanso_hasta: '14:00',
}));
const SERVICIO = {
  id: 's1',
  nombre: 'Corte clásico con barba y cejas perfiladas',
  duracion_min: 120,
  precio: 1450000,
  visible: true,
  activo: true,
};
const BARBERO = {
  id: 'b1',
  nombre: PERSONA,
  color: 0,
  identificador: 'maximiliano',
  descripcion: 'Degradados, diseños, tijera y navaja. Más de diez años en el oficio.',
  especialidades: ['Degradado', 'Corte clásico con tijera', 'Barba', 'Diseños', 'Niños', 'Color'],
  instagram: 'https://instagram.com/maximiliano',
  tiktok: 'https://tiktok.com/@maximiliano',
  youtube: 'https://youtube.com/@maximiliano',
  facebook: 'https://facebook.com/maximiliano',
  foto: null,
  activo: true,
  servicios: ['s1'],
  promedio: 4.8,
  calificaciones: 1234,
  acceso: { correo: CORREO, activo: false, es_dueno: false },
  es_mio: true,
  horario: HORARIO,
};
/** Nueve trabajos; los videos, con el nombre de red y el texto más largos. */
const TRABAJOS = Array.from({ length: 9 }, (_, i) => ({
  id: `t${i}`,
  red: i % 3 === 1 ? 'instagram' : i === 2 ? 'web' : null,
  enlace:
    i % 3 === 1
      ? 'https://instagram.com/reel/abc'
      : i === 2
        ? 'https://videos.barberia-de-los-compadres-del-centro.com.co/trabajo'
        : null,
  reproductor: i % 3 === 1 ? 'https://www.instagram.com/reel/abc/embed' : null,
  portada: `/v1/fotos/${i}.jpg`,
  texto: i === 1 ? 'Degradado bajo con diseño a navaja y barba perfilada, como lo pidió' : '',
}));
const PERMISO = {
  id: 'p1',
  barbero_id: 'b1',
  barbero: PERSONA,
  desde: '2026-12-28',
  hasta: '2027-01-15',
  hora_desde: null,
  hora_hasta: null,
  motivo: 'Vacaciones de fin de año con la familia en la costa.',
  estado: 'pendiente',
  es_mio: true,
  pedido_por_dueno: false,
  solicitado_en: '2026-12-26',
  respondido_en: null,
  anulado_en: null,
  respuesta: '',
};

const cita = (id: string, barbero_id: string, hora: string, estado: string) => ({
  id,
  barbero_id,
  servicio_id: 's1',
  fecha: '2026-12-26',
  hora,
  duracion_min: 120,
  nombre: 'Maximiliano José',
  apellido: 'Buenaventura-Etxeberria',
  servicio: SERVICIO.nombre,
  precio: SERVICIO.precio,
  nota: 'Llego cinco minutos tarde porque salgo del trabajo a esa misma hora.',
  estado,
  celular: '573000000000',
  // Una por resolver: la marca tiene que caber junto a la de estado.
  en_permiso: id === 'c2',
  asiste: id === 'c2',
  codigo: 'a'.repeat(86),
  ...(estado === 'cancelada' && { cancelada_por: 'barbero' }),
});
const COLUMNA = {
  id: 'b1',
  nombre: PERSONA,
  color: 0,
  turnos: [
    { desde: '09:00', hasta: '12:00' },
    { desde: '14:00', hasta: '19:00' },
  ],
  descanso: { desde: '12:00', hasta: '14:00' },
  permisos: [],
};
const CITAS = [
  cita('c1', 'b1', '09:00', 'completada'),
  cita('c2', 'b1', '14:00', 'reservada'),
  cita('c3', 'b1', '17:00', 'cancelada'),
  cita('c4', 'b2', '10:00', 'confirmada'),
  cita('c5', 'b3', '10:00', 'no_asistio'),
];

/** «Mi corte» lleno: foto, tres referencias y una nota larga. */
const CORTE = {
  nota: 'Degradado bajo a los lados, tijera arriba y la línea sin marcar. La barba, pareja.',
  mostrar: true,
  perfil: 'p',
  fotos: ['a', 'b', 'c'],
};
const NOTA = {
  con_ficha: true,
  texto: 'Tijera arriba y máquina 2 a los lados. No le gusta la navaja en la nuca.',
  autor: PERSONA,
  cambiada: '2026-09-12',
};
const CLIENTE = {
  id: 'k1',
  nombre: 'Maximiliano José',
  apellido: 'Buenaventura-Etxeberria',
  celular: '+573000000000',
  ultima_visita: '2026-12-12',
};
const CLIENTES = [
  CLIENTE,
  { ...CLIENTE, id: 'k2', nombre: 'Camila', apellido: 'Rojas' },
  { ...CLIENTE, id: 'k3', nombre: 'Laura', apellido: 'Díaz', ultima_visita: null },
];
const VISITA = {
  id: 'c1',
  barbero_id: 'b1',
  fecha: '2026-12-12',
  hora: '15:00',
  servicio: SERVICIO.nombre,
  barbero: PERSONA,
  precio: SERVICIO.precio,
  estado: 'completada',
  por_venir: false,
};
const FICHA = {
  ...CLIENTE,
  nota: NOTA,
  resumen: {
    barbero: PERSONA,
    servicio: SERVICIO.nombre,
    ultima_visita: '2026-12-12',
    inasistencias: 1,
  },
  citas: [
    { ...VISITA, id: 'c2', fecha: '2026-12-29', estado: 'confirmada', por_venir: true },
    VISITA,
    { ...VISITA, id: 'c0', fecha: '2026-11-14', estado: 'no_asistio' },
    { ...VISITA, id: 'c9', fecha: '2025-10-17', estado: 'cancelada' },
  ],
};

function agenda(rol: 'dueno' | 'barbero') {
  const dueno = rol === 'dueno';
  return {
    fecha: '2026-12-26',
    hoy: '2026-12-26',
    ahora: '15:00',
    rol,
    permisos: { confirmar: true, ver_celular: true, agendar: true },
    barberos: dueno
      ? [COLUMNA, { ...COLUMNA, id: 'b2', color: 6 }, { ...COLUMNA, id: 'b3', color: 4 }]
      : [COLUMNA],
    citas: dueno ? CITAS : CITAS.filter((c) => c.barbero_id === 'b1'),
    // Cifras grandes a propósito.
    resumen: { citas: 48, por_confirmar: 12, atendidas: 30, ...(dueno && { ingresos: 145000000 }) },
  };
}

export type Caso = 'dueno' | 'barbero' | 'sin-configurar' | 'sin-barberia' | 'dia-lleno';

/** La marca con todo al máximo: descripción sin un solo espacio y las cuatro redes. */
const MARCA = {
  descripcion: 'x'.repeat(200),
  direccion: 'Carrera 100 # 123-456, Centro Comercial La Esmeralda, local 2045, Popayán, Cauca',
  mapa: 'https://maps.app.goo.gl/abc',
  instagram: BARBERO.instagram,
  tiktok: BARBERO.tiktok,
  youtube: BARBERO.youtube,
  facebook: BARBERO.facebook,
  paleta: 'orquidea',
  fondo: null,
};

const OPINION = {
  estrellas: 4,
  nombre: 'Maximiliano',
  comentario: 'x'.repeat(280),
  mes: '2025-09',
};

const CALIFICACION = {
  cita_id: 'c1',
  barbero_id: 'b1',
  barbero: PERSONA,
  estrellas: 2,
  nombre: 'Maximiliano',
  comentario: 'x'.repeat(280),
  fecha: '2025-09-12',
  oculta: true,
};

function miCita(cita: string, estado: string, calificable: string) {
  return {
    cita,
    codigo: 'abc',
    barberia: NOMBRE,
    barbero: PERSONA,
    servicio: SERVICIO.nombre,
    precio: SERVICIO.precio,
    moneda: 'COP',
    fecha: '2026-12-29',
    hora: '15:00',
    estado,
    pasada: estado !== 'confirmada',
    calificable,
    calificacion: null,
  };
}

function respuestas(caso: Caso): Record<string, unknown> {
  const rol = caso === 'barbero' ? 'barbero' : 'dueno';
  const barberia = { id: '1', slug: 'compadres', nombre: NOMBRE, rol };
  const vacia = caso === 'sin-configurar';
  const fila = {
    id: '1',
    slug: 'compadres',
    nombre: NOMBRE,
    estado: 'en_gracia',
    paga_hasta: '2026-12-31',
  };
  return {
    '/v1/yo':
      caso === 'sin-barberia'
        ? { correo: CORREO, es_superadmin: false, barberias: [] }
        : { correo: CORREO, es_superadmin: true, barberias: [barberia] },
    '/v1/barberias/1': { ...barberia, estado: 'en_gracia', moneda: 'COP' },
    '/v1/barberias/1/servicios': vacia ? [] : [SERVICIO, { ...SERVICIO, id: 's2', activo: false }],
    // Dos, para que una cita tenga a quién pasar.
    '/v1/barberias/1/barberos': vacia
      ? []
      : [BARBERO, { ...BARBERO, id: 'b2', color: 6, es_mio: false }],
    // El barbero todavía no ha publicado ni confirmado el permiso de imagen.
    '/v1/barberias/1/barberos/b1/portafolio': {
      publicaciones: rol === 'barbero' ? [] : TRABAJOS,
      permiso_confirmado: rol !== 'barbero',
      maximo: 30,
    },
    '/v1/publico/barberias/compadres/barberos/maximiliano': { publicaciones: TRABAJOS },
    '/v1/publico/barberias/compadres/barberos/maximiliano/calificaciones': {
      promedio: 4.8,
      total: 1234,
      hay_mas: true,
      lista: [OPINION, { ...OPINION, estrellas: 5, comentario: 'Muy buen degradado.' }],
    },
    '/v1/barberias/1/calificaciones': {
      promedio: 4.8,
      total: 1234,
      hay_mas: true,
      lista: [CALIFICACION, { ...CALIFICACION, cita_id: 'c2', oculta: false }],
    },
    '/v1/barberias/1/permisos': [PERMISO, { ...PERMISO, id: 'p2', estado: 'aprobado' }],
    '/v1/barberias/1/agenda': agenda(rol),
    '/v1/barberias/1/espera': [
      {
        id: 'e1',
        nombre: 'Maximiliano José Rodríguez Bustamante de la Santísima Trinidad',
        celular: '+573001234567',
        servicio: 'Corte clásico con tijera + Arreglo de barba con toalla caliente',
        barbero: 'Maximiliano José Rodríguez Bustamante',
      },
      { id: 'e2', nombre: 'x'.repeat(80), celular: null, servicio: 'Corte', barbero: null },
    ],
    '/v1/barberias/1/permisos/p1/citas': [CITAS[1], cita('c6', 'b1', '10:00', 'confirmada')],
    '/v1/barberias/1/permisos/p2/citas': [],
    '/v1/barberias/1/barberos/b1/permisos': { confirmar: true, ver_celular: false, agendar: false },
    '/v1/barberias/1/clientes': vacia
      ? { clientes: [], hay_mas: false, total: 0 }
      : { clientes: CLIENTES, hay_mas: true, total: 128 },
    '/v1/barberias/1/reportes': {
      desde: '2026-12-28',
      hasta: '2027-01-03',
      en_curso: true,
      total: { total: 12_480_000, citas: 412, variacion: -38 },
      barberos:
        rol === 'barbero'
          ? []
          : [
              {
                id: 'b1',
                nombre: 'Maximiliano José Rodríguez Bustamante',
                cifras: { total: 11_230_000, citas: 380, variacion: 125 },
              },
              { id: 'b2', nombre: 'Santiago', cifras: { total: 1_250_000, citas: 32 } },
            ],
    },
    '/v1/barberias/1/clientes/k1': FICHA,
    '/v1/barberias/1/clientes/buscar': CLIENTES,
    '/v1/barberias/1/citas/c2/nota': NOTA,
    '/v1/barberias/1/citas/c2/corte': CORTE,
    '/v1/barberias/1/solicitudes': CITAS.filter((c) => c.estado === 'reservada'),
    '/v1/barberias/1/ajustes': {
      nombre: NOMBRE,
      whatsapp: '3000000000',
      intervalo_min: 30,
      confirma_sola: true,
      plazo_cancelacion_h: 2,
      anticipacion_min: 30,
    },
    '/v1/admin/barberias': [fila, { ...fila, id: '2', estado: 'suspendida' }],
    '/v1/admin/errores': [
      {
        id: 'e1',
        mensaje:
          'TypeError: Cannot read properties of undefined (reading «configuracionDeLaBarberiaConUnNombreMuyLargo»)',
        traza:
          'TypeError: Cannot read properties of undefined\n    at Agenda (https://parceflow.com/assets/index-Cby84FVb.js:12:34567)\n    at renderWithHooks (https://parceflow.com/assets/index-Cby84FVb.js:40:1200)',
        pantalla: '/b/:slug/barberos/:bid/perfil/portafolio',
        version: '3f2a9c1d8b7e',
        equipo: 'Android, Samsung',
        veces: 128,
        primera: '2026-12-20 09:00',
        ultima: '2026-12-26 22:45',
      },
    ],
    '/v1/admin/barberias/1': {
      ...fila,
      zona_horaria: 'America/Bogota',
      moneda: 'COP',
      siguiente_paga_hasta: '2027-01-31',
      duenos: [{ id: 'd1', correo: CORREO, activo: true }],
      pagos: [
        {
          fecha: '2026-12-01',
          medio: 'transferencia',
          moneda: 'COP',
          paga_hasta: '2026-12-31',
          valor: 1450000,
        },
      ],
    },
    '/v1/publico/barberias/compadres': {
      nombre: NOMBRE,
      whatsapp: '3000000000',
      moneda: 'COP',
      hoy: '2026-12-26',
      recibe_reservas: true,
      servicios: [SERVICIO],
      barberos: [BARBERO],
      ...(vacia ? { paleta: 'chiva', fondo: null } : { ...MARCA, logo: 'l.jpg', portada: 'p.jpg' }),
    },
    '/v1/barberias/1/pagina': { ...MARCA, logo: '/v1/fotos/l.jpg', portada: '/v1/fotos/p.jpg' },
    '/v1/publico/barberias/compadres/disponibilidad':
      caso === 'dia-lleno'
        ? { horas: [], espera: true }
        : { horas: ['09:00', '11:30', '15:00'], espera: false },
    // Sin configurar es quien todavía no ha creado su perfil de cliente.
    ...(vacia
      ? {}
      : {
          '/v1/mi/cuenta': { nombre: PERSONA, celular: '+573001234567' },
          '/v1/mi/cumple': {
            cumple: { dia: 30, mes: 9 },
            barberias: [
              { nombre: NOMBRE, descuento: 100, texto: null },
              { nombre: NOMBRE, descuento: null, texto: 'x'.repeat(80) },
            ],
          },
          '/v1/mi/corte': CORTE,
          '/v1/mi/barberias': [
            {
              id: 'b1',
              nombre: NOMBRE,
              slug: 'compadres',
              visitas: 12,
              promedio: 4.5,
              ultima_visita: '2026-12-20',
              favorita: true,
            },
          ],
          '/v1/mi/citas': {
            proximas: [miCita('m1', 'confirmada', 'no')],
            historial: [
              miCita('m2', 'completada', 'disponible'),
              { ...miCita('m3', 'completada', 'hecha'), calificacion: { estrellas: 4 } },
              miCita('m4', 'cancelada', 'no'),
            ],
            hay_mas: true,
          },
        }),
    '/v1/publico/cita': {
      slug: 'compadres',
      barberia: NOMBRE,
      whatsapp: '3000000000',
      moneda: 'COP',
      nombre: PERSONA,
      servicio: SERVICIO.nombre,
      barbero: PERSONA,
      precio: SERVICIO.precio,
      duracion_min: 30,
      fecha: '2026-12-29',
      hora: '15:00',
      inicio_utc: '2026-12-29T20:00:00Z',
      hoy: '2026-12-26',
      estado: 'reservada',
      cancelada_por: null,
      asiste: false,
      movida: true,
      pasada: false,
      en_plazo: true,
      cancelar_hasta_fecha: '2026-12-29',
      cancelar_hasta_hora: '13:00',
      calificable: 'no',
      calificacion: null,
      logo: 'l.jpg',
      paleta: MARCA.paleta,
      fondo: MARCA.fondo,
      direccion: MARCA.direccion,
      mapa: MARCA.mapa,
    },
  };
}

/** Responde la API desde el navegador: estas pruebas no necesitan servidor ni base. */
export async function fingirApi(page: Page, caso: Caso) {
  const datos = respuestas(caso);
  await page.route('**/v1/**', (ruta) => {
    if (ruta.request().url().includes('/fotos/')) {
      return ruta.fulfill({
        contentType: 'image/svg+xml',
        body: '<svg xmlns="http://www.w3.org/2000/svg" width="900" height="1200"><rect width="900" height="1200" fill="#8a93ad"/><circle cx="450" cy="520" r="260" fill="#4d5875"/></svg>',
      });
    }
    // El código del enlace dice en qué momento está la cita.
    const codigo = ruta.request().headers()['x-codigo-cita'];
    const camino = new URL(ruta.request().url()).pathname;
    if (camino === '/v1/publico/cita' && (codigo === 'atendida' || codigo === 'hecha')) {
      return ruta.fulfill({
        json: {
          ...(datos[camino] as object),
          estado: 'completada',
          pasada: true,
          ...(codigo === 'atendida'
            ? { calificable: 'disponible' }
            : { calificable: 'hecha', calificacion: { estrellas: 4, comentario: 'x'.repeat(280) } }),
        },
      });
    }
    // Guardar un cambio devuelve la cita.
    const cuerpo =
      ruta.request().method() === 'PUT'
        ? cita('c2', 'b1', '15:00', 'reservada')
        : datos[new URL(ruta.request().url()).pathname];
    return cuerpo === undefined
      ? ruta.fulfill({ status: 404, json: { codigo: 'no_encontrada' } })
      : ruta.fulfill({ json: cuerpo });
  });
}
