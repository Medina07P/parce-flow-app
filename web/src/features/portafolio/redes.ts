export const RED_VIDEO: Record<string, string> = {
  youtube: 'YouTube',
  tiktok: 'TikTok',
  instagram: 'Instagram',
  facebook: 'Facebook',
  drive: 'Drive',
};

/** Cómo se llama de dónde viene: la red, o el dominio si es otro sitio. */
export function sitio({ red, enlace }: { red?: string | null; enlace?: string | null }) {
  if (!red) return null;
  return RED_VIDEO[red] ?? new URL(enlace!).hostname.replace(/^www\./, '');
}
