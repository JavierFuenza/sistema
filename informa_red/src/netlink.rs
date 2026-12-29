//! Lo mínimo de netlink genérico para preguntar por el wifi (`nl80211`).

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};

const NLMSG_ERROR: u16 = 2;
const NLMSG_DONE: u16 = 3;
const PEDIDO: u16 = 0x01;
const CONFIRMAR: u16 = 0x04;
/// `NLM_F_ROOT | NLM_F_MATCH`: todos los elementos.
pub const TODOS: u16 = 0x300;

const CONTROL: u16 = 0x10;
const PEDIR_FAMILIA: u8 = 3;
const FAMILIA_ID: u16 = 1;
const FAMILIA_NOMBRE: u16 = 2;

/// Un atributo: su tipo y sus datos.
pub type Atributo<'a> = (u16, &'a [u8]);

fn alinear(n: usize) -> usize {
    (n + 3) & !3
}

/// Separa una tira de atributos. Lo que venga cortado se ignora.
pub fn atributos(mut datos: &[u8]) -> Vec<Atributo<'_>> {
    let mut v = Vec::new();
    while datos.len() >= 4 {
        let largo = usize::from(u16::from_ne_bytes([datos[0], datos[1]]));
        // Los dos bits altos del tipo son marcas, no parte del número.
        let tipo = u16::from_ne_bytes([datos[2], datos[3]]) & 0x3fff;
        if largo < 4 || largo > datos.len() {
            break;
        }
        v.push((tipo, &datos[4..largo]));
        datos = &datos[alinear(largo).min(datos.len())..];
    }
    v
}

pub fn atributo(datos: &[u8], tipo: u16) -> Option<&[u8]> {
    atributos(datos)
        .into_iter()
        .find_map(|(t, d)| (t == tipo).then_some(d))
}

fn mensaje(familia: u16, marcas: u16, serie: u32, orden: u8, attrs: &[Atributo]) -> Vec<u8> {
    let mut m = vec![0u8; 4];
    m.extend_from_slice(&familia.to_ne_bytes());
    m.extend_from_slice(&marcas.to_ne_bytes());
    m.extend_from_slice(&serie.to_ne_bytes());
    m.extend_from_slice(&0u32.to_ne_bytes());
    // Cabecera genérica: orden, versión y dos bytes reservados.
    m.extend_from_slice(&[orden, 1, 0, 0]);
    for (tipo, datos) in attrs {
        m.extend_from_slice(&((datos.len() + 4) as u16).to_ne_bytes());
        m.extend_from_slice(&tipo.to_ne_bytes());
        m.extend_from_slice(datos);
        m.resize(alinear(m.len()), 0);
    }
    let largo = m.len() as u32;
    m[..4].copy_from_slice(&largo.to_ne_bytes());
    m
}

pub struct Netlink {
    socket: OwnedFd,
    serie: u32,
    /// Número que el kernel le dio a `nl80211` en este arranque.
    pub nl80211: u16,
}

impl Netlink {
    pub fn abrir() -> io::Result<Self> {
        // SAFETY: `socket` no recibe punteros.
        let fd = unsafe {
            libc::socket(
                libc::AF_NETLINK,
                libc::SOCK_RAW | libc::SOCK_CLOEXEC,
                libc::NETLINK_GENERIC,
            )
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `fd` es un descriptor recién abierto y sin otro dueño.
        let socket = unsafe { OwnedFd::from_raw_fd(fd) };
        // El kernel contesta de inmediato; el plazo evita colgarse si no.
        let plazo = libc::timeval {
            tv_sec: 2,
            tv_usec: 0,
        };
        // SAFETY: `plazo` vive durante la llamada y se pasa su tamaño.
        unsafe {
            libc::setsockopt(
                fd,
                libc::SOL_SOCKET,
                libc::SO_RCVTIMEO,
                std::ptr::addr_of!(plazo).cast(),
                std::mem::size_of_val(&plazo) as libc::socklen_t,
            )
        };
        let mut n = Netlink {
            socket,
            serie: 0,
            nl80211: 0,
        };
        let r = n.pedir(
            CONTROL,
            0,
            PEDIR_FAMILIA,
            &[(FAMILIA_NOMBRE, b"nl80211\0")],
        )?;
        n.nl80211 = r
            .iter()
            .find_map(|m| atributo(m, FAMILIA_ID))
            .and_then(|d| d.try_into().ok())
            .map(u16::from_ne_bytes)
            .ok_or_else(|| io::Error::other("el kernel no tiene nl80211"))?;
        Ok(n)
    }

    /// Envía una orden y junta los atributos de cada respuesta.
    pub fn pedir(
        &mut self,
        familia: u16,
        marcas: u16,
        orden: u8,
        attrs: &[Atributo],
    ) -> io::Result<Vec<Vec<u8>>> {
        self.serie = self.serie.wrapping_add(1);
        let marcas = PEDIDO | marcas | if marcas & TODOS == 0 { CONFIRMAR } else { 0 };
        let m = mensaje(familia, marcas, self.serie, orden, attrs);
        let fd = self.socket.as_raw_fd();
        // SAFETY: se pasa el largo del arreglo.
        if unsafe { libc::send(fd, m.as_ptr().cast(), m.len(), 0) } < 0 {
            return Err(io::Error::last_os_error());
        }
        let mut respuestas = Vec::new();
        let mut bufer = vec![0u8; 32 * 1024];
        loop {
            // SAFETY: se pasa el largo del arreglo.
            let n = unsafe { libc::recv(fd, bufer.as_mut_ptr().cast(), bufer.len(), 0) };
            if n <= 0 {
                return Err(io::Error::last_os_error());
            }
            if leer_respuestas(&bufer[..n as usize], self.serie, &mut respuestas)? {
                return Ok(respuestas);
            }
        }
    }
}

/// Agrega los mensajes de `datos` y devuelve `true` al llegar al final.
pub fn leer_respuestas(
    mut datos: &[u8],
    serie: u32,
    respuestas: &mut Vec<Vec<u8>>,
) -> io::Result<bool> {
    let u32_en = |d: &[u8], i: usize| u32::from_ne_bytes([d[i], d[i + 1], d[i + 2], d[i + 3]]);
    while datos.len() >= 16 {
        let largo = u32_en(datos, 0) as usize;
        if largo < 16 || largo > datos.len() {
            break;
        }
        let tipo = u16::from_ne_bytes([datos[4], datos[5]]);
        if u32_en(datos, 8) == serie {
            match tipo {
                NLMSG_DONE => return Ok(true),
                NLMSG_ERROR if largo >= 20 => {
                    let codigo = u32_en(datos, 16) as i32;
                    return match codigo {
                        // Error cero: es la confirmación.
                        0 => Ok(true),
                        e => Err(io::Error::from_raw_os_error(e.saturating_neg())),
                    };
                }
                _ if largo >= 20 => respuestas.push(datos[20..largo].to_vec()),
                _ => {}
            }
        }
        datos = &datos[alinear(largo).min(datos.len())..];
    }
    Ok(false)
}
