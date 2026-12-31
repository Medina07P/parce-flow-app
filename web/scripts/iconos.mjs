/** Iconos de la web instalada, con las barras de `Logo.tsx`. `CANAL=chrome` usa el Chrome instalado. */
import { chromium } from '@playwright/test';

const navegador = await chromium.launch({ channel: process.env.CANAL });
const pagina = await navegador.newPage();
for (const lado of [180, 192, 512]) {
  await pagina.setViewportSize({ width: lado, height: lado });
  await pagina.setContent(
    `<body style="margin:0;background:#0b0b0c;display:grid;place-items:center;height:${lado}px">
      <svg width="${lado * 0.6}" height="${lado * 0.6}" viewBox="0 0 22 22">
        <rect x="1" y="3" width="20" height="4" rx="2" fill="#ffc21a"/>
        <rect x="1" y="9" width="14" height="4" rx="2" fill="#6d8bff"/>
        <rect x="1" y="15" width="8" height="4" rx="2" fill="#e0393e"/>
      </svg>
    </body>`,
  );
  await pagina.screenshot({ path: `public/icono-${lado}.png` });
}
await navegador.close();
