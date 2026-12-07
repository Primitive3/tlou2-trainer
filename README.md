# TLOU2 Trainer

Trainer **standalone** para **The Last of Us Part II Remastered v1.6.10721.0105** con 11 cheats, escrito en Rust puro (FFI directo a kernel32/user32/gdi32/dwmapi, **sin crates externos**). Sin Cheat Engine, sin instalador: un solo .exe de ~287 KB.

**Web:** https://tlou2-trainer.vercel.app · **Descarga directa:** [/descargas/TLOU2Trainer.exe](public/descargas/TLOU2Trainer.exe)

![TLOU2 Trainer](public/screenshot.png)

## Los 11 cheats

| # | Cheat | # | Cheat |
|---|-------|---|-------|
| 1 | Salud infinita | 7 | Durabilidad de armas inf. |
| 2 | Estamina infinita | 8 | Sin sway de arma |
| 3 | Oxígeno infinito | 9 | Armas precisas |
| 4 | Munición sin recarga | 10 | Sin retroceso |
| 5 | Lanzallamas sin recarga | 11 | Fuego rápido |
| 6 | Items/mun/puntos infinitos | | |

## Cómo funciona

- **11 hooks inline (trampolines)** + **5 parches de bytes directos**, inyectados en `tlou-ii.exe` vía `VirtualAllocEx`/`WriteProcessMemory`.
- Las firmas AOB se resuelven con **scan de patrones en memoria** (16 firmas, ver `docs/aobs_final.txt`).
- Los trampolines se **generan offline** con keystone+capstone (`src/build_trampolines2.py`) y se embeben como arrays de bytes (`src/trampolines.rs`).
- Los cheats que comparten un global (p. ej. Salud + filtro de ID) apuntan conrip-relativo **al mismo global** dentro de la región reservada.
- La UI es 100% custom-draw (GDI double-buffered): tarjetas, LED, switches pill, hover/press, tema oscuro.
- **Al cerrar la ventana se restauran todos los bytes** (`disable_all()`).
- Solo singleplayer: sin riesgo de ban, logros OK.

## Compilar desde el código

Requisitos: [Rust](https://rustup.rs) (toolchain MSVC x86_64, probado con rustc 1.96) en Windows.

```powershell
rustc --edition 2021 src/main.rs -o TLOU2Trainer.exe
```

Para regenerar los trampolines (solo si cambiás la lógica de hooks): Python 3 con `keystone-engine` y `capstone`:

```powershell
pip install keystone-engine capstone
python src/build_trampolines2.py   # genera src/trampolines.rs
```

## Estructura

```
src/main.rs            motor: FFI, scan AOB, hooks, Game
src/ui.rs              GUI Win32 custom-draw (tema oscuro)
src/trampolines.rs     bytes de los 11 trampolines (generado)
src/build_trampolines2.py  codegen de trampolines (keystone+capstone)
docs/aobs_final.txt    las 16 firmas AOB del juego
docs/funcional.txt     scripts [ENABLE]/[DISABLE] de la tabla .CT original
public/                sitio web (index.html + descargas/)
```

## Uso

1. Abrí el juego (v1.6.10721.0105) y cargá una partida.
2. Ejecutá `TLOU2Trainer.exe` — se conecta solo y escanea las firmas.
3. Activá los cheats con los interruptores. Si abriste el trainer antes que el juego, apretá **Adjuntar juego**.

## Licencia

MIT. No afiliado a Naughty Dog / Sony Interactive Entertainment.
