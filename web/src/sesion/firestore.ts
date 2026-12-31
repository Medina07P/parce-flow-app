import { getApp } from 'firebase/app';
import { doc, getFirestore, onSnapshot } from 'firebase/firestore';

/** Avisa cada vez que cambia el contador de la señal. Devuelve cómo dejar de escuchar. */
export function escucharSenal(senal: string, alCambiar: () => void, alFallar: () => void) {
  return onSnapshot(doc(getFirestore(getApp()), 'senales', senal), alCambiar, alFallar);
}
