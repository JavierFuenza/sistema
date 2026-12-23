use hora::{corregir, VEINTE_ANOS};

const COMPILADO: u64 = 1_800_000_000;

#[test]
fn un_reloj_bueno_no_se_toca() {
    assert_eq!(corregir(COMPILADO + 100, None, COMPILADO), None);
    assert_eq!(corregir(COMPILADO, None, COMPILADO), None);
}

#[test]
fn un_reloj_atrasado_toma_la_mejor_hora_conocida() {
    assert_eq!(corregir(0, None, COMPILADO), Some(COMPILADO));
    assert_eq!(corregir(0, Some(COMPILADO + 500), COMPILADO), Some(COMPILADO + 500));
    assert_eq!(corregir(COMPILADO + 100, Some(COMPILADO + 500), COMPILADO), Some(COMPILADO + 500));
}

#[test]
fn ignora_una_hora_guardada_absurda() {
    assert_eq!(corregir(0, Some(5), COMPILADO), Some(COMPILADO));
    assert_eq!(corregir(0, Some(u64::MAX), COMPILADO), Some(COMPILADO));
}

#[test]
fn un_reloj_demasiado_adelantado_tambien_se_corrige() {
    assert_eq!(corregir(COMPILADO + VEINTE_ANOS + 1, None, COMPILADO), Some(COMPILADO));
    assert_eq!(corregir(u64::MAX, Some(COMPILADO + 9), COMPILADO), Some(COMPILADO + 9));
}

#[test]
fn valores_extremos() {
    assert_eq!(corregir(u64::MAX, None, u64::MAX), None);
}
