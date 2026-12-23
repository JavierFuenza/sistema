/// 20 años en segundos (sin contar años bisiestos).
pub const VEINTE_ANOS: u64 = 20 * 365 * 24 * 60 * 60;

/// Decide qué hora poner al encender, antes de tener red.
/// Devuelve `Some(piso)` si hay que corregir el reloj, o `None` si no.
pub fn corregir(reloj: u64, guardada: Option<u64>, compilado: u64) -> Option<u64> {
    let tope = compilado.saturating_add(VEINTE_ANOS);
    let guardada_valida = guardada.filter(|g| *g <= tope);
    let piso = compilado.max(guardada_valida.unwrap_or(0));
    if reloj < piso || reloj > tope {
        Some(piso)
    } else {
        None
    }
}
