#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aviso {
    Bajo,
    MuyBajo,
    Apagar,
}

/// Decide qué aviso dar cuando cambia la carga de la batería.
/// Las reglas se revisan en orden y vale la primera que se cumple.
pub fn aviso(anterior: u8, actual: u8, cargando: bool) -> Option<Aviso> {
    if cargando {
        return None;
    }
    if actual <= 4 {
        return Some(Aviso::Apagar);
    }
    if anterior > 7 && actual <= 7 {
        return Some(Aviso::MuyBajo);
    }
    if anterior > 15 && actual <= 15 {
        return Some(Aviso::Bajo);
    }
    None
}
