use std::collections::BTreeMap;

use serde::Deserialize;

use crate::version::Version;

const MAX_BYTES: usize = 16384;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Texto,
    Grafico,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ficha {
    pub nombre: String,
    pub version: Version,
    pub tipo: Tipo,
    pub ejecutar: String,
    pub interfaces: BTreeMap<String, u32>,
    pub memoria_mb: u32,
    pub procesos: u32,
    pub red: bool,
    pub llaves_ssh: bool,
    pub carpetas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    DemasiadoGrande,
    Formato,
    Campo(&'static str),
}

#[derive(Deserialize)]
struct Crudo {
    nombre: String,
    version: String,
    tipo: String,
    ejecutar: String,
    interfaces: BTreeMap<String, u32>,
    limites: Limites,
    permisos: Option<Permisos>,
}

#[derive(Deserialize)]
struct Limites {
    memoria_mb: u32,
    procesos: u32,
}

#[derive(Deserialize, Default)]
struct Permisos {
    #[serde(default)]
    red: bool,
    #[serde(default)]
    llaves_ssh: bool,
    #[serde(default)]
    carpetas: Vec<String>,
}

fn nombre_valido(nombre: &str) -> bool {
    let largo = nombre.chars().count();
    (1..=40).contains(&largo)
        && !nombre.starts_with('-')
        && nombre
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn ruta_ejecutar_valida(ruta: &str) -> bool {
    !ruta.contains('\\')
        && !ruta.chars().any(char::is_control)
        && ruta
            .split('/')
            .all(|parte| !parte.is_empty() && parte != "." && parte != "..")
}

fn carpeta_valida(carpeta: &str) -> bool {
    !carpeta.is_empty()
        && !carpeta.split('/').any(|parte| parte == "..")
        && !carpeta.chars().any(char::is_control)
}

/// Lee una ficha de paquete en TOML. Devuelve el primer error según el orden de las reglas.
pub fn leer(texto: &str) -> Result<Ficha, Error> {
    if texto.len() > MAX_BYTES {
        return Err(Error::DemasiadoGrande);
    }
    let crudo: Crudo = toml::from_str(texto).map_err(|_| Error::Formato)?;

    if !nombre_valido(&crudo.nombre) {
        return Err(Error::Campo("nombre"));
    }
    let version = crate::version::leer(&crudo.version).ok_or(Error::Campo("version"))?;
    let tipo = match crudo.tipo.as_str() {
        "texto" => Tipo::Texto,
        "grafico" => Tipo::Grafico,
        _ => return Err(Error::Campo("tipo")),
    };
    if !ruta_ejecutar_valida(&crudo.ejecutar) {
        return Err(Error::Campo("ejecutar"));
    }
    if !crudo.interfaces.contains_key("paquete") {
        return Err(Error::Campo("interfaces"));
    }
    let limites = crudo.limites;
    if !(1..=1024).contains(&limites.memoria_mb) || !(1..=256).contains(&limites.procesos) {
        return Err(Error::Campo("limites"));
    }
    let permisos = crudo.permisos.unwrap_or_default();
    if permisos.carpetas.len() > 16 || !permisos.carpetas.iter().all(|c| carpeta_valida(c)) {
        return Err(Error::Campo("permisos"));
    }

    Ok(Ficha {
        nombre: crudo.nombre,
        version,
        tipo,
        ejecutar: crudo.ejecutar,
        interfaces: crudo.interfaces,
        memoria_mb: limites.memoria_mb,
        procesos: limites.procesos,
        red: permisos.red,
        llaves_ssh: permisos.llaves_ssh,
        carpetas: permisos.carpetas,
    })
}
