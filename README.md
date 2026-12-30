<div align="center">
  <img src="assets/icons/kora-ink-mic.png" alt="Kora Mic Logo" width="112" height="112" />
  <h1>Kora Mic</h1>
  <p><strong>Tu voz con calidad de estudio, sin ruido visual y con un motor nativo ultraligero para Windows.</strong></p>

  <p>
    <a href="https://github.com/Alesimm/KoraMic/releases/latest">
      <img src="https://img.shields.io/github/v/release/Alesimm/KoraMic?style=flat-square&color=2c4fb0&label=Versi%C3%B3n" alt="Última versión" />
    </a>
    <a href="https://github.com/Alesimm/KoraMic/actions/workflows/ci.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/Alesimm/KoraMic/ci.yml?style=flat-square&label=CI" alt="Estado de CI" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/Licencia-MIT-18191c?style=flat-square" alt="Licencia MIT" />
    </a>
    <img src="https://img.shields.io/badge/Plataforma-Windows%2010%20%2F%2011-0078d4?style=flat-square" alt="Windows 10/11" />
    <a href="https://github.com/Alesimm/KoraMic/releases">
      <img src="https://img.shields.io/github/downloads/Alesimm/KoraMic/total?style=flat-square&color=c63838&label=Descargas" alt="Descargas totales" />
    </a>
  </p>

  <p>
    <a href="https://github.com/Alesimm/KoraMic/releases/latest">Descargar v1.2.0</a> ·
    <a href="#características">Características</a> ·
    <a href="#inicio-rápido">Inicio rápido</a> ·
    <a href="#compilar-desde-el-código-fuente">Compilar</a> ·
    <a href="CHANGELOG.md">Changelog</a>
  </p>
</div>

---

**Kora Mic** es una aplicación de código abierto para **Windows 10 y 11 (x64)** pensada para quienes quieren que su micrófono suene claro, cálido y profesional en **Discord, juegos, reuniones o streaming**, con controles simples de entender y un consumo mínimo de recursos en segundo plano (~5–6 MB de memoria privada al minimizarse a la bandeja).

## Características

### Diseño limpio y cómodo
- **Modo Claro y Modo Oscuro** con faders de estudio, botones con micro-LED y transiciones fluidas.
- **Pantalla de bienvenida animada** al iniciar desde cero y **apertura suave sin destellos** al volver desde la bandeja.
- **Tamaño de ventana configurable** en vivo desde *Ajustes → General*: **Compacto (`984×600`)**, **Normal (`1120×680`)** y **Amplio (`1280×760`)**.
- **Configuración completa con barra lateral** (*General*, *Audio y sistema*, *Atajos globales*, *Cambio automático*, *Actualizaciones*).
- **Modo Guía interactivo:** pasa el ratón por cualquier control para leer al instante qué hace.
- **Asistente inicial de 30 segundos** para dejar listo tu micrófono, salidas y perfil en el primer arranque.

### Procesamiento de voz en tiempo real
- **Panel 2D de Tono:** ajusta el carácter de tu voz entre *Cálido*, *Brillo*, *Presencia* y *Suave*.
- **Ecualizador de 3 bandas (`±18 dB`):** control independiente de *Graves*, *Medios* y *Agudos*.
- **Supresión de ruido inteligente (RNNoise):** reduce tecleo, ventiladores y ruido ambiente en tiempo real en Rust puro, compatible con **cualquier frecuencia de muestreo** (`44.1 / 48 / 96 kHz`) y con control de intensidad.
- **Dinámica y protección:** *Compresor vocal*, *Noise Gate* con **Umbral** y **Caída (`40–1200 ms`)**, **Corte grave** (filtro anti-retumbo, 80 Hz), **Mono** y **Limitador suave (`-1.0 dBFS` knee / `-0.2 dBFS` techo)**.
- **Laboratorio Experimental:** *Calidez armónica*, *Cuerpo grave*, *De-Esser* de banda dividida (suaviza las «S» sin apagar graves ni vocales), *Pitch* (`-6` a `+6 st`), *Reverb de sala* y *Modo Radio / Comms*.
- **Herramientas de precisión vocal:** **Auto-ajustar** (mide ruido y voz en 4 s para calibrar Ganancia y Umbral), **Probar 5 s** (grabación en memoria sin escribir en disco), **Original A/B** (comparación instantánea sin efectos), **Peak-Hold** real y **reconexión automática** de micrófonos USB.
- **Monitoreo en vivo (`Oír en A`):** escúchate en tus auriculares mientras ajustas cada efecto sin cortar la salida virtual.

### Mezclador de audio del sistema (v1.1.0)
- **Control por aplicación:** ajusta volumen y silencio de cada app (juegos, música, navegador, llamadas y sonidos del sistema) desde la pestaña **Mezclador** con medidores de pico en vivo.
- **Volumen maestro y acceso rápido:** control general del dispositivo de salida, restablecimiento rápido al `100 %` y acceso directo al ruteo por aplicación de Windows.

### Perfiles, atajos y segundo plano
- **Perfiles personalizables:** cambia, crea, elimina, restaura y **exporta/importa en JSON** (también accesibles desde el submenú de la bandeja).
- **Grabador interactivo de atajos globales:** silenciar, siguiente perfil y **atajos directos por perfil concreto** (por defecto `Ctrl+Shift+M` silenciar, `Ctrl+Shift+P` siguiente perfil).
- **Cambio automático por aplicación o juego (desactivado por defecto):** prioridad configurable (`▲`/`▼`), retorno opcional al perfil base al cerrar la app y detección nativa ligera sin subprocesos.
- **Inicio con Windows y acceso a configuración:** toggle directo en *Ajustes → General* y botón para abrir la carpeta de `settings.json`.
- **Segundo plano ultraligero e instancia única:** al cerrar la ventana se libera la interfaz y solo sigue activo el motor de audio con tooltip vivo en la bandeja; al reabrir recupera la misma instancia sin duplicar iconos.
- **Actualizador integrado:** comprobación automática en segundo plano (filtrando versiones preliminares) y actualización en 1 clic desde GitHub Releases, verificada con su huella SHA-256.

---

## Inicio rápido

1. Descarga el archivo `.zip` portable desde [**Releases**](https://github.com/Alesimm/KoraMic/releases/latest), descomprímelo y ejecuta `KoraMic.exe`.
2. *(Para usar tu voz mejorada en Discord, OBS o juegos)* Instala un cable virtual de audio compatible (1 entrada / 1 salida) y elígelo en **Salida → Bus B (Korabus)**.
3. Sigue el asistente de bienvenida de 30 segundos para elegir tu micrófono (**Entrada**), tus auriculares (**Bus A**) y tu perfil inicial.
4. En **Discord, Zoom o tus juegos**, selecciona la salida del cable virtual como micrófono de entrada.

---

## Estructura del proyecto

```text
KoraMic/
├── assets/icons/           # Logo e iconos vectoriales y raster (app y bandeja)
├── public/icons/           # Iconos servidos en la interfaz
├── scripts/                # Utilidades para renderizar y empaquetar iconos
├── src/                    # Interfaz (TypeScript + CSS, sin frameworks pesados)
│   ├── main.ts
│   └── styles.css
├── src-tauri/              # Backend nativo en Rust + Tauri v2
│   ├── src/
│   │   ├── audio/          # Motor WASAPI, cadena DSP y RNNoise
│   │   ├── lib.rs          # Comandos Tauri, bandeja, atajos y splash
│   │   ├── settings.rs     # Persistencia, perfiles y reglas por app
│   │   └── updater.rs      # Comprobación y actualización vía GitHub Releases
│   ├── capabilities/
│   └── tauri.conf.json
├── index.html              # Consola principal y panel de configuración
├── splash.html             # Pantalla de bienvenida animada
├── CHANGELOG.md
├── CONTRIBUTING.md
├── SECURITY.md
└── LICENSE
```

---

## Privacidad y seguridad

- **Procesamiento 100 % local:** tu voz nunca sale de tu equipo. No hay telemetría ni cuentas.
- **Compatible con juegos y anti-cheat:** funciona completamente en espacio de usuario usando **WASAPI** y **`RegisterHotKey`** (sin hooks de teclado de bajo nivel ni drivers propios).
- Consulta [SECURITY.md](SECURITY.md) para más detalles.

---

## Compilar desde el código fuente

Requisitos: **Windows 10/11**, **Rust** (`stable`), **Node.js 20+** y **WebView2 Runtime**.

```powershell
# 1. Instalar dependencias del frontend
npm install

# 2. Ejecutar pruebas unitarias del motor de audio
cargo test --manifest-path src-tauri/Cargo.toml

# 3. Compilar ejecutable de producción con la interfaz embebida
npm run build
cargo build --release --manifest-path src-tauri/Cargo.toml --features custom-protocol
```

---

## Hoja de ruta

- [x] **`v0.5.0`** — Consola Claro/Oscuro, Modo Guía, perfiles, EQ 3 bandas, panel 2D de Tono, Noise Gate con caída ajustable y actualizador automático.
- [x] **`v0.6.0`** — Supresión de ruido neuronal (RNNoise en Rust puro) y detección mejorada de puertos virtuales.
- [x] **`v0.7.0`** — De-Esser, Pitch en tiempo real, Reverb de sala y exportar/importar perfiles en JSON.
- [x] **`v0.8.0`** — Atajos globales seguros y base de cambio automático (desactivado por defecto).
- [x] **`v1.0.x`** — Lanzamiento estable con bienvenida animada, asistente inicial, vista completa de Configuración, grabador de atajos (incluidos atajos directos por perfil), panel por app con prioridad y retorno al perfil base, selector de tamaño de ventana, inicio con Windows y apertura sin destellos.
- [x] **`v1.1.0`** — Mezclador de audio del sistema por aplicación, RNNoise universal (cualquier frecuencia de muestreo), De-Esser de banda dividida, limitador suave, Auto-ajustar, Probar 5 s en memoria, Original A/B, Peak-Hold, reconexión automática USB y submenú de perfiles en bandeja.
- [x] **`v1.2.0`** — Mezclador con canal propio por aplicación, controles sin chasquidos, actualizaciones verificadas, reconexión de audio más fiable y accesibilidad mejorada.
- [ ] **`v1.3+`** — Perfiles comunitarios y visualización avanzada por aplicación.

---

## Contribuir y licencia

Las contribuciones son bienvenidas — revisa [CONTRIBUTING.md](CONTRIBUTING.md) y el historial de versiones en [CHANGELOG.md](CHANGELOG.md).

Distribuido bajo licencia **MIT**. Consulta [LICENSE](LICENSE).
