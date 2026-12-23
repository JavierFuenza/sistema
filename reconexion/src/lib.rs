use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evento {
    Caida,
    Fallo,
    RedNueva,
    Conectado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accion {
    Nada,
    IntentarYa,
    Esperar(Duration),
}

/// Decide cuándo volver a intentar una conexión cortada.
/// `Default` deja el estado "con conexión", que es como empieza.
#[derive(Default)]
pub struct Reconexion {
    sin_red: bool,
    fallos: u32,
}

impl Reconexion {
    pub fn procesar(&mut self, evento: Evento) -> Accion {
        match evento {
            Evento::Caida => {
                if self.sin_red {
                    Accion::Nada
                } else {
                    self.sin_red = true;
                    self.fallos = 0;
                    Accion::IntentarYa
                }
            }
            Evento::Fallo => {
                if !self.sin_red {
                    return Accion::Nada;
                }
                self.fallos = self.fallos.saturating_add(1);
                let segundos = match self.fallos {
                    1 => 1,
                    2 => 2,
                    3 => 4,
                    4 => 8,
                    _ => 10,
                };
                Accion::Esperar(Duration::from_secs(segundos))
            }
            Evento::RedNueva => {
                if self.sin_red {
                    self.fallos = 0;
                    Accion::IntentarYa
                } else {
                    Accion::Nada
                }
            }
            Evento::Conectado => {
                self.sin_red = false;
                self.fallos = 0;
                Accion::Nada
            }
        }
    }

    pub fn sin_conexion(&self) -> bool {
        self.sin_red
    }
}
