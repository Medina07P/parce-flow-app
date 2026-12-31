//! Tope de peticiones por clave en una ventana móvil. En memoria, por instancia.

use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

pub struct Limitador {
    tope: usize,
    ventana: Duration,
    marcas: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl Limitador {
    pub fn new(tope: usize, ventana: Duration) -> Self {
        Self {
            tope,
            ventana,
            marcas: Mutex::default(),
        }
    }

    pub fn permitir(&self, clave: &str, ahora: Instant) -> bool {
        let mut marcas = self.marcas.lock().unwrap_or_else(PoisonError::into_inner);
        let vigente = |t: &Instant| ahora.saturating_duration_since(*t) < self.ventana;
        // Para que las IP de paso no se acumulen sin fin.
        if marcas.len() >= 10_000 {
            marcas.retain(|_, cola| cola.back().is_some_and(vigente));
        }
        let cola = marcas.entry(clave.to_owned()).or_default();
        while cola.front().is_some_and(|t| !vigente(t)) {
            cola.pop_front();
        }
        let cabe = cola.len() < self.tope;
        if cabe {
            cola.push_back(ahora);
        }
        cabe
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deja_pasar_hasta_el_tope_y_vuelve_a_abrir_al_salir_de_la_ventana() {
        let limite = Limitador::new(2, Duration::from_secs(60));
        let inicio = Instant::now();
        assert!(limite.permitir("a", inicio));
        assert!(limite.permitir("a", inicio));
        assert!(!limite.permitir("a", inicio + Duration::from_secs(59)));
        assert!(limite.permitir("b", inicio));
        assert!(limite.permitir("a", inicio + Duration::from_secs(61)));
    }
}
