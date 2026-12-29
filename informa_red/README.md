# informa_red

`murta-red` escribe cada 5 segundos, si cambió, `/run/murta/red` en el formato
de `estado_red`. El cable va primero; si no hay, pregunta al kernel por el wifi
(`nl80211`).

`examples/adhoc.rs` sirve para probarlo en un equipo virtual con
`mac80211_hwsim`: se une una interfaz, se espera unos 10 segundos y se une la
otra.
