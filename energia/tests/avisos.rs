use energia::{aviso, Aviso::*};

#[test]
fn avisa_una_vez_al_cruzar() {
    assert_eq!(aviso(16, 15, false), Some(Bajo));
    assert_eq!(aviso(15, 14, false), None);
    assert_eq!(aviso(8, 7, false), Some(MuyBajo));
    assert_eq!(aviso(7, 6, false), None);
}

#[test]
fn si_salta_varios_umbrales_da_el_mas_grave() {
    assert_eq!(aviso(20, 6, false), Some(MuyBajo));
    assert_eq!(aviso(20, 3, false), Some(Apagar));
}

#[test]
fn con_4_o_menos_siempre_apaga() {
    assert_eq!(aviso(4, 4, false), Some(Apagar));
    assert_eq!(aviso(0, 0, false), Some(Apagar));
}

#[test]
fn cargando_no_avisa() {
    assert_eq!(aviso(16, 15, true), None);
    assert_eq!(aviso(5, 2, true), None);
}

#[test]
fn si_sube_no_avisa() {
    assert_eq!(aviso(10, 20, false), None);
    assert_eq!(aviso(5, 6, false), None);
}
