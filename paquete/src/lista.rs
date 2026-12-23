use std::collections::BTreeSet;

use serde::Deserialize;

use crate::version::Version;

const MAX_BYTES: usize = 262144;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    pub nombre: String,
    pub version: Version,
    pub tamano: u64,
    pub sha256: String,
    pub sistema_minimo: Version,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lista {
    pub numero: u64,
    pub paquetes: Vec<Entrada>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    DemasiadoGrande,
    Formato,
    Antigua,
    Repetido,
    Campo(&'static str),
}

#[derive(Deserialize)]
struct Crudo {
    numero: u64,
    #[serde(default)]
    paquete: Vec<CrudoEntrada>,
}

#[derive(Deserialize)]
struct CrudoEntrada {
    nombre: String,
    version: String,
    tamano: u64,
    sha256: String,
    sistema_minimo: String,
}

fn nombre_valido(nombre: &str) -> bool {
    let largo = nombre.chars().count();
    (1..=40).contains(&largo)
        && !nombre.starts_with('-')
        && nombre
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn sha256_valido(suma: &str) -> bool {
    suma.len() == 64 && suma.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Acepta una lista de versiones probadas si su `numero` no es menor que `ultimo`.
/// Las reglas se revisan en orden y se devuelve el primer error.
pub fn aceptar(texto: &str, ultimo: u64) -> Result<Lista, Error> {
    if texto.len() > MAX_BYTES {
        return Err(Error::DemasiadoGrande);
    }
    let crudo: Crudo = toml::from_str(texto).map_err(|_| Error::Formato)?;

    if crudo.numero < ultimo {
        return Err(Error::Antigua);
    }

    let mut nombres = BTreeSet::new();
    let mut paquetes = Vec::with_capacity(crudo.paquete.len());
    for e in crudo.paquete {
        if !nombre_valido(&e.nombre) {
            return Err(Error::Campo("nombre"));
        }
        if !nombres.insert(e.nombre.clone()) {
            return Err(Error::Repetido);
        }
        if !sha256_valido(&e.sha256) {
            return Err(Error::Campo("sha256"));
        }
        let version = crate::version::leer(&e.version).ok_or(Error::Campo("version"))?;
        let sistema_minimo =
            crate::version::leer(&e.sistema_minimo).ok_or(Error::Campo("sistema_minimo"))?;
        paquetes.push(Entrada {
            nombre: e.nombre,
            version,
            tamano: e.tamano,
            sha256: e.sha256,
            sistema_minimo,
        });
    }

    Ok(Lista { numero: crudo.numero, paquetes })
}
