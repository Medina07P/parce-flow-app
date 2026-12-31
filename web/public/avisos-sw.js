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
      if (ruta?.startsWith('/b/')) return self.clients.openWindow(ruta);
      const cache = await caches.open('avisos');
      const guardada = await cache.match(`/aviso/${cita}`);
      await self.clients.openWindow(guardada ? await guardada.text() : '/');
    })(),
  );
});
