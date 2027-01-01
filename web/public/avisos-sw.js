/* Recibe los avisos de parce-flow y guarda la aplicación para abrirla sin conexión (spec 07e). */
self.addEventListener('push', (evento) => {
  const datos = evento.data?.json()?.data;
  if (!datos?.titulo) return;
  evento.waitUntil(
    self.registration.showNotification(datos.titulo, {
      body: datos.cuerpo,
      tag: datos.cita,
      renotify: true,
      icon: '/icono-192.png',
      data: { cita: datos.cita, ruta: datos.ruta },
    }),
  );
});

// El del equipo trae la ruta. El del cliente no: el enlace quedó guardado en su celular.
self.addEventListener('notificationclick', (evento) => {
  evento.notification.close();
  const { cita, ruta } = evento.notification.data;
  evento.waitUntil(
    (async () => {
      if (ruta?.startsWith('/b/') || ruta === '/admin') return self.clients.openWindow(ruta);
      const cache = await caches.open('avisos');
      const guardada = await cache.match(`/aviso/${cita}`);
      await self.clients.openWindow(guardada ? await guardada.text() : '/');
    })(),
  );
});

const APP = 'app';

async function ponerAlDia() {
  const respuesta = await fetch('/precache.json', { cache: 'no-store' });
  if (!respuesta.ok) return;
  const lista = await respuesta.json();
  const cache = await caches.open(APP);
  const hay = (await cache.keys()).map((p) => new URL(p.url).pathname);
  // La página se vuelve a pedir siempre; los archivos con huella no cambian.
  await cache.addAll(lista.filter((ruta) => ruta === '/' || !hay.includes(ruta)));
  await Promise.all(hay.filter((ruta) => !lista.includes(ruta)).map((ruta) => cache.delete(ruta)));
}

self.addEventListener('install', (evento) => {
  evento.waitUntil(ponerAlDia().then(() => self.skipWaiting()));
});

self.addEventListener('activate', (evento) => evento.waitUntil(self.clients.claim()));

self.addEventListener('fetch', (evento) => {
  const { request } = evento;
  const url = new URL(request.url);
  if (request.method !== 'GET' || url.origin !== self.location.origin) return;
  if (url.pathname.startsWith('/v1/')) return;
  // Con red manda la red; la copia es solo para cuando no la hay.
  if (request.mode === 'navigate') {
    evento.respondWith(
      fetch(request).then(
        (respuesta) => {
          evento.waitUntil(ponerAlDia().catch(() => {}));
          return respuesta;
        },
        async () => (await caches.match('/', { cacheName: APP, ignoreVary: true })) ?? Response.error(),
      ),
    );
    return;
  }
  evento.respondWith(
    caches.match(request, { cacheName: APP, ignoreVary: true }).then((copia) => copia ?? fetch(request)),
  );
});
