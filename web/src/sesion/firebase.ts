import { initializeApp } from 'firebase/app';
import {
  createUserWithEmailAndPassword,
  deleteUser,
  getAuth,
  GoogleAuthProvider,
  onAuthStateChanged,
  sendEmailVerification,
  sendPasswordResetEmail,
  signInWithEmailAndPassword,
  signInWithPopup,
  signOut,
} from 'firebase/auth';
import type { Auth, UsuarioSesion } from './auth';
import { configFirebase } from './configFirebase';

export function crearAuthFirebase(): Auth {
  const auth = getAuth(
    initializeApp(configFirebase()),
  );
  auth.languageCode = 'es';
  const oyentes = new Set<(usuario: UsuarioSesion | null) => void>();
  const actual = (): UsuarioSesion | null =>
    auth.currentUser && {
      correo: auth.currentUser.email ?? '',
      verificado: auth.currentUser.emailVerified,
    };
  const avisar = () => oyentes.forEach((oyente) => oyente(actual()));
  const conUsuario = () => {
    if (!auth.currentUser) throw new Error('sin sesión');
    return auth.currentUser;
  };

  return {
    observar(alCambiar) {
      oyentes.add(alCambiar);
      const dejar = onAuthStateChanged(auth, () => alCambiar(actual()));
      return () => {
        oyentes.delete(alCambiar);
        dejar();
      };
    },
    async entrarConGoogle() {
      await signInWithPopup(auth, new GoogleAuthProvider());
    },
    async entrarConCorreo(correo, clave) {
      await signInWithEmailAndPassword(auth, correo, clave);
    },
    async crearCuenta(correo, clave) {
      const { user } = await createUserWithEmailAndPassword(auth, correo, clave);
      await sendEmailVerification(user);
    },
    async recuperarClave(correo) {
      await sendPasswordResetEmail(auth, correo);
    },
    async reenviarVerificacion() {
      await sendEmailVerification(conUsuario());
    },
    async actualizar() {
      await conUsuario().reload();
      // El token anterior todavía dice que el correo no está verificado.
      await conUsuario().getIdToken(true);
      avisar();
    },
    token: () => conUsuario().getIdToken(),
    fotoDeGoogle: () =>
      auth.currentUser?.providerData.find((p) => p.providerId === 'google.com')?.photoURL ?? null,
    async borrarUsuario() {
      try {
        await deleteUser(conUsuario());
      } catch (error) {
        // Firebase pide haber entrado hace poco; la cuenta de parce-flow ya se borró.
        if ((error as { code?: string }).code !== 'auth/requires-recent-login') throw error;
        await signOut(auth);
      }
    },
    salir: () => signOut(auth),
  };
}
