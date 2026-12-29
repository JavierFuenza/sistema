//! Averigua cómo está conectado el equipo: cable, wifi o nada.

pub mod netlink;

use std::io;
use std::path::Path;

use estado_red::Estado;
use netlink::{atributo, Netlink, TODOS};

const VER_INTERFAZ: u8 = 5;
const VER_ESTACION: u8 = 17;
const INDICE: u16 = 3;
const INFO_ESTACION: u16 = 21;
const NOMBRE_RED: u16 = 52;
const SENAL: u16 = 7;

/// De dBm a un porcentaje: -100 o menos es 0 y -50 o más es 100.
pub fn porcentaje(dbm: i8) -> u8 {
    (2 * (i16::from(dbm) + 100)).clamp(0, 100) as u8
}

/// Hay un cable conectado en una tarjeta de red de verdad (no inalámbrica ni
/// virtual, como la de Tailscale). `raiz` es `/`, salvo en las pruebas.
pub fn cable(raiz: &Path) -> bool {
    let Ok(interfaces) = std::fs::read_dir(raiz.join("sys/class/net")) else {
        return false;
    };
    interfaces.flatten().any(|i| {
        let d = i.path();
        d.join("device").exists()
            && !d.join("phy80211").exists()
            && std::fs::read_to_string(d.join("carrier")).is_ok_and(|c| c.trim() == "1")
    })
}

/// La red wifi de la interfaz y su señal, si está asociada a una.
pub fn estacion(interfaz: &[u8], estaciones: &[Vec<u8>]) -> Option<Estado> {
    let nombre = atributo(interfaz, NOMBRE_RED)?;
    let dbm = estaciones.iter().find_map(|e| {
        let info = atributo(e, INFO_ESTACION)?;
        atributo(info, SENAL)?.first().map(|&b| b as i8)
    })?;
    Some(Estado::Wifi {
        nombre: String::from_utf8_lossy(nombre).into_owned(),
        senal: porcentaje(dbm),
    })
}

fn wifi(n: &mut Netlink) -> io::Result<Option<Estado>> {
    let familia = n.nl80211;
    for i in n.pedir(familia, TODOS, VER_INTERFAZ, &[])? {
        let Some(indice) = atributo(&i, INDICE) else {
            continue;
        };
        let estaciones = n.pedir(familia, TODOS, VER_ESTACION, &[(INDICE, indice)])?;
        if let Some(e) = estacion(&i, &estaciones) {
            return Ok(Some(e));
        }
    }
    Ok(None)
}

/// El estado actual. El cable va primero, porque es el que se usa.
/// Un equipo sin wifi, o un error al preguntar, cuenta como sin wifi.
pub fn averiguar(raiz: &Path, netlink: Option<&mut Netlink>) -> Estado {
    if cable(raiz) {
        return Estado::Cable;
    }
    netlink
        .and_then(|n| wifi(n).ok().flatten())
        .unwrap_or(Estado::Desconectado)
}

/// Escribe `texto` de una vez: quien lea ve el archivo anterior o el nuevo.
pub fn reemplazar(ruta: &Path, texto: &str) -> io::Result<()> {
    if let Some(carpeta) = ruta.parent() {
        std::fs::create_dir_all(carpeta)?;
    }
    let temporal = ruta.with_extension("nuevo");
    std::fs::write(&temporal, texto)?;
    std::fs::rename(temporal, ruta)
}
