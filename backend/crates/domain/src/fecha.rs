/// Día del calendario, contado desde el 1 de enero de 1970.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fecha(i32);

impl Fecha {
    pub fn desde_dias(dias: i32) -> Self {
        Self(dias)
    }

    pub fn dias(self) -> i32 {
        self.0
    }
}
