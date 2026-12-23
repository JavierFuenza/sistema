#!/bin/sh
# Uso, desde la raíz del repositorio: sh docs/prueba-guia.sh
f=docs/guia-robo.md
falla() { echo "FALLA: $1"; exit 1; }
[ -f "$f" ] || falla "no existe $f"
anterior=0
for paso in Tailscale SSH Proxmox GitHub Wi-Fi; do
  n=$(grep -n "^## .*$paso" "$f" | head -1 | cut -d: -f1)
  [ -n "$n" ] || falla "falta el título del paso $paso"
  [ "$n" -gt "$anterior" ] || falla "el paso $paso está fuera de orden"
  anterior=$n
done
[ "$(grep -c '^## ' "$f")" -eq 5 ] || falla "deben ser 5 títulos"
[ "$(wc -l < "$f")" -le 60 ] || falla "más de 60 líneas"
grep -Eq '([0-9]{1,3}\.){3}[0-9]{1,3}' "$f" && falla "tiene una dirección IP"
grep -Eqi '\.ts\.net|[a-z0-9_]+@[a-z0-9.-]+|BEGIN .*KEY' "$f" && falla "tiene un nombre de equipo, usuario o llave"
[ "$(grep -c '____' "$f")" -ge 5 ] || falla "faltan los espacios para completar (____)"
echo "BIEN"
