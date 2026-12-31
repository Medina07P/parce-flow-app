import { expect, test } from '@playwright/test';

test('un cliente reserva desde el celular', async ({ page }) => {
  // Un celular distinto cada vez: nadie pasa de tres citas futuras.
  const celular = `3${String(Date.now()).slice(-9)}`;
  await page.goto('/b/e2e');

  // Se toca la tarjeta, como una persona: el `radio` de adentro no se ve.
  const tocar = (nombre: string) =>
    page.locator(`label:has(input[name=${nombre}])`).first().click();
  await tocar('servicio');
  await tocar('barbero'); // «Cualquiera» va primero
  // El segundo día, mañana: hoy puede que ya no queden horas.
  await page.locator('label:has(input[name=dia])').nth(1).click();
  await tocar('hora');
  await page.getByRole('textbox', { name: 'Nombre' }).fill('Camila');
  await page.getByRole('textbox', { name: 'Apellido' }).fill('Rojas');
  await page.getByRole('textbox', { name: 'Celular' }).fill(celular);
  await page.getByRole('checkbox', { name: /Autorizo/ }).check();

  // La verificación tarda un momento en entregar el comprobante. Se pulsa una sola vez:
  // cada intento cuenta para el límite de peticiones.
  await expect(page.locator('[name=cf-turnstile-response]')).toHaveValue(/.+/, {
    timeout: 30_000,
  });
  await page.getByRole('button', { name: 'Confirmar reserva' }).click();
  await expect(page.getByRole('heading', { name: 'Tu cita quedó lista' })).toBeVisible();

  await page.getByRole('link', { name: 'Ver mi cita' }).click();
  await page.getByRole('button', { name: 'Confirmar que asisto' }).click();
  await expect(page.getByText('Confirmaste que asistes')).toBeVisible();
  await page.getByRole('button', { name: 'Cancelar mi cita' }).click();
  await page.getByRole('button', { name: 'Sí, cancelar mi cita' }).click();
  await expect(page.getByRole('heading', { name: 'Cancelaste tu cita' })).toBeVisible();
});

test('desde la página de un barbero se reserva con él', async ({ page }) => {
  await page.goto('/b/e2e/con/santiago');
  await expect(page.getByRole('heading', { name: 'Santiago' })).toBeVisible();
  await page.getByRole('link', { name: 'Reservar con Santiago' }).click();
  await expect(page.getByText('Reservas con Santiago')).toBeVisible();
  await page.locator('label:has(input[name=servicio])').first().click();
  await expect(page.getByRole('radio', { name: /Santiago/ })).toBeChecked();
  await expect(page.getByRole('heading', { name: 'Día y hora' })).toBeVisible();
});
