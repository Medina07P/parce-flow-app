const ERRORES: Record<string, string> = {
  'auth/invalid-credential': 'Correo o contraseña incorrectos.',
  'auth/email-already-in-use': 'Ese correo ya tiene cuenta. Entra o recupera la contraseña.',
  'auth/weak-password': 'La contraseña debe tener al menos 6 caracteres.',
  'auth/invalid-email': 'Ese correo no es válido.',
  'auth/too-many-requests': 'Demasiados intentos. Espera un momento.',
  'auth/network-request-failed': 'Sin conexión. Vuelve a intentarlo.',
};

export function mensajeDe(error: unknown): string {
  const codigo = (error as { code?: string }).code ?? '';
  return ERRORES[codigo] ?? 'No se pudo completar. Intenta de nuevo.';
}

