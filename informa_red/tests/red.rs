use std::fs;

use estado_red::Estado;
use informa_red::netlink::{atributos, leer_respuestas};
use informa_red::{cable, estacion, porcentaje};

fn atributo(tipo: u16, datos: &[u8]) -> Vec<u8> {
    let mut v = ((datos.len() + 4) as u16).to_ne_bytes().to_vec();
    v.extend_from_slice(&tipo.to_ne_bytes());
    v.extend_from_slice(datos);
    v.resize((v.len() + 3) & !3, 0);
    v
}

#[test]
fn lee_el_nombre_y_la_senal() {
    let interfaz = [atributo(3, &5u32.to_ne_bytes()), atributo(52, b"casa")].concat();
    // La señal viene dentro de la información de la estación, con la marca de anidado.
    let estaciones = vec![atributo(21 | 0x8000, &atributo(7, &[(-60i8) as u8]))];
    assert_eq!(
        estacion(&interfaz, &estaciones),
        Some(Estado::Wifi { nombre: "casa".into(), senal: 80 })
    );
    assert_eq!(estacion(&interfaz, &[]), None);
    assert_eq!(estacion(&atributo(3, &[5, 0, 0, 0]), &estaciones), None);
    assert_eq!((porcentaje(-128), porcentaje(-75), porcentaje(0)), (0, 50, 100));
}

#[test]
fn lo_cortado_o_ajeno_no_rompe() {
    assert!(atributos(&[200, 0, 1, 0, 9]).is_empty());
    assert!(atributos(&[0, 0, 1, 0]).is_empty());
    let mut salida = Vec::new();
    assert!(!leer_respuestas(&[1, 2, 3], 1, &mut salida).unwrap());
    // Un error del kernel para nuestro pedido.
    let mut m = 20u32.to_ne_bytes().to_vec();
    m.extend_from_slice(&2u16.to_ne_bytes());
    m.extend_from_slice(&0u16.to_ne_bytes());
    m.extend_from_slice(&1u32.to_ne_bytes());
    m.extend_from_slice(&0u32.to_ne_bytes());
    m.extend_from_slice(&(-19i32).to_ne_bytes());
    assert!(leer_respuestas(&m, 1, &mut salida).is_err());
    // El mismo mensaje para otro pedido se ignora.
    assert!(!leer_respuestas(&m, 2, &mut salida).unwrap());
}

#[test]
fn el_cable_cuenta_solo_en_una_tarjeta_de_verdad() {
    let raiz = std::env::temp_dir().join(format!("murta-red-{}", std::process::id()));
    let _ = fs::remove_dir_all(&raiz);
    let poner = |nombre: &str, carrier: &str, extra: &[&str]| {
        let d = raiz.join("sys/class/net").join(nombre);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("carrier"), carrier).unwrap();
        for e in extra {
            fs::create_dir_all(d.join(e)).unwrap();
        }
    };
    assert!(!cable(&raiz));
    poner("tailscale0", "1\n", &[]);
    poner("wlan0", "1\n", &["device", "phy80211"]);
    poner("eth0", "0\n", &["device"]);
    assert!(!cable(&raiz));
    fs::write(raiz.join("sys/class/net/eth0/carrier"), "1\n").unwrap();
    assert!(cable(&raiz));
    fs::remove_dir_all(&raiz).unwrap();
}
