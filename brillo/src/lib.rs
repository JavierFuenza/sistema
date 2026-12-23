/// Un paso es un décimo de `maximo`, redondeado hacia arriba.
fn paso(maximo: u32) -> u32 {
    maximo.div_ceil(10)
}

/// Sube un paso, sin pasar `maximo`.
pub fn subir(actual: u32, maximo: u32) -> u32 {
    if maximo == 0 {
        return 0;
    }
    actual.saturating_add(paso(maximo)).min(maximo)
}

/// Baja un paso, sin bajar de 1.
pub fn bajar(actual: u32, maximo: u32) -> u32 {
    if maximo == 0 {
        return 0;
    }
    actual.saturating_sub(paso(maximo)).max(1).min(maximo)
}

/// Baja el brillo a `porcentaje` de `maximo` (redondeado hacia abajo, mínimo 1).
/// Nunca lo sube. Un porcentaje mayor que 100 cuenta como 100.
pub fn con_bateria(actual: u32, maximo: u32, porcentaje: u8) -> u32 {
    if maximo == 0 {
        return 0;
    }
    let p = u64::from(porcentaje.min(100));
    let objetivo = (u64::from(maximo) * p / 100).max(1) as u32;
    actual.min(objetivo)
}
