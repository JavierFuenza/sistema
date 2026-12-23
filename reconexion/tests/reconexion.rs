use reconexion::{Accion, Evento::*, Reconexion};
use std::time::Duration;

fn esperar(s: u64) -> Accion { Accion::Esperar(Duration::from_secs(s)) }

#[test]
fn al_caerse_intenta_al_tiro() {
    let mut r = Reconexion::default();
    assert!(!r.sin_conexion());
    assert_eq!(r.procesar(Caida), Accion::IntentarYa);
    assert!(r.sin_conexion());
}

#[test]
fn espera_cada_vez_mas_hasta_10_segundos() {
    let mut r = Reconexion::default();
    r.procesar(Caida);
    for s in [1, 2, 4, 8, 10, 10, 10] {
        assert_eq!(r.procesar(Fallo), esperar(s));
    }
}

#[test]
fn una_red_nueva_reinicia_la_espera() {
    let mut r = Reconexion::default();
    r.procesar(Caida);
    r.procesar(Fallo);
    r.procesar(Fallo);
    assert_eq!(r.procesar(RedNueva), Accion::IntentarYa);
    assert_eq!(r.procesar(Fallo), esperar(1));
}

#[test]
fn conectado_vuelve_al_comienzo() {
    let mut r = Reconexion::default();
    r.procesar(Caida);
    r.procesar(Fallo);
    assert_eq!(r.procesar(Conectado), Accion::Nada);
    assert!(!r.sin_conexion());
    assert_eq!(r.procesar(Caida), Accion::IntentarYa);
    assert_eq!(r.procesar(Fallo), esperar(1));
}

#[test]
fn lo_que_no_corresponde_no_hace_nada() {
    let mut r = Reconexion::default();
    assert_eq!(r.procesar(Fallo), Accion::Nada);
    assert_eq!(r.procesar(RedNueva), Accion::Nada);
    r.procesar(Caida);
    r.procesar(Fallo);
    assert_eq!(r.procesar(Caida), Accion::Nada);
    assert_eq!(r.procesar(Fallo), esperar(2));
}
