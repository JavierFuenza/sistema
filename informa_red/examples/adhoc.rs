//! Solo para probar en un equipo virtual con `mac80211_hwsim`: une una interfaz
//! a una red ad hoc, para que exista una señal que leer.
//! Uso: `adhoc wlan0 nombre`, con la interfaz abajo.

use informa_red::netlink::{atributo, Netlink, TODOS};

const VER_INTERFAZ: u8 = 5;
const CAMBIAR_INTERFAZ: u8 = 6;
const UNIR_ADHOC: u8 = 43;

fn main() -> std::io::Result<()> {
    let mut args = std::env::args().skip(1);
    let interfaz = args.next().unwrap_or_else(|| "wlan0".into());
    let red = args.next().unwrap_or_else(|| "murta".into());
    let mut n = Netlink::abrir()?;
    let familia = n.nl80211;
    let indice = n
        .pedir(familia, TODOS, VER_INTERFAZ, &[])?
        .iter()
        .find(|i| atributo(i, 4).is_some_and(|d| d.strip_suffix(b"\0") == Some(interfaz.as_bytes())))
        .and_then(|i| atributo(i, 3).map(<[u8]>::to_vec))
        .ok_or_else(|| std::io::Error::other("no existe esa interfaz"))?;
    match std::env::args().nth(3).as_deref() {
        None => {
            // Tipo ad hoc.
            n.pedir(familia, 0, CAMBIAR_INTERFAZ, &[(3, &indice), (5, &1u32.to_ne_bytes())])?;
        }
        Some(_) => {
            n.pedir(
                familia,
                0,
                UNIR_ADHOC,
                &[(3, &indice), (52, red.as_bytes()), (38, &2412u32.to_ne_bytes())],
            )?;
        }
    }
    Ok(())
}
