import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';
import './index.css';
import { crearAuthFirebase } from './sesion/firebase';

createRoot(document.getElementById('raiz')!).render(
  <StrictMode>
    <App auth={crearAuthFirebase()} />
  </StrictMode>,
);
