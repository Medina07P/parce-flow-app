/* Recibe los avisos de parce-flow. No guarda páginas (eso es del spec 07e). */
self.addEventListener('push', (evento) => {
  const datos = evento.data?.json()?.data;
  if (!datos?.titulo) return;
  evento.waitUntil(
    self.registration.showNotification(datos.titulo, {
      body: datos.cuerpo,
      tag: datos.cita,
      renotify: true,
      icon: '/icono-192.png',
      data: { cita: datos.cita },
    }),
  );
});

// El aviso no trae el enlace: se guardó en este celular al activarlo.
self.addEventListener('notificationclick', (evento) => {
  evento.notification.close();
  evento.waitUntil(
    (async () => {
      const cache = await caches.open('avisos');
      const guardada = await cache.match(`/aviso/${evento.notification.data.cita}`);
      await self.clients.openWindow(guardada ? await guardada.text() : '/');
    })(),
  );
});
