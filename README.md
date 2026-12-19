# Kora Mic

**Tu voz con calidad de estudio, sin ruido visual y con un motor nativo ultraligero en Rust.**

Kora Mic es una aplicación de código abierto para **Windows 10 y 11** diseñada para quienes quieren que su micrófono suene claro, cálido y profesional en **Discord, juegos, reuniones o streaming**, con controles simples de entender y un consumo mínimo de recursos en segundo plano.

---

## Qué incluye Kora Mic (`v1.0.0`)

- **Pantalla de bienvenida animada + Asistente inicial de 30 segundos:** Al iniciar se muestra el logotipo animado de Kora Mic en el centro de la pantalla, seguido de un asistente rápido en 3 pasos para elegir tu micrófono (con medidor en vivo), tus salidas y tu perfil inicial. Puedes repetirlo cuando quieras desde *Ajustes*.
- **Interfaz limpia en Modo Claro y Modo Oscuro:** Ventana fija sin scroll ni elementos innecesarios, faders de estudio, botones con micro-LED, transiciones fluidas y menú desplegable de **Ajustes**.
- **Modo Guía interactivo:** Activa el botón **Guía** y pasa el ratón por cualquier perilla, botón o barra para ver al instante qué hace y cómo usarlo.
- **Escúchate en tiempo real (`Oír en A`):** Prueba cada cambio de tu voz en tus auriculares antes de hablar en Discord o en una llamada.
- **Control total de tono y ecualización:**
  - **Panel 2D de Tono:** Mueve el punto entre *Cálido*, *Brillo*, *Presencia* y *Suave* para moldear el carácter de tu voz.
  - **Ecualizador de 3 bandas (`±18 dB`):** Ajuste independiente de *Graves*, *Medios* y *Agudos*.
  - **Supresión de ruido inteligente (RNNoise):** Filtra tecleo, ventiladores y ruido ambiente en tiempo real en Rust puro.
  - **Dinámica y protección:** *Compresor vocal*, *Noise Gate* con perilla de **Umbral** y **Caída (`40–1200 ms`)** para evitar cortes bruscos al terminar de hablar, **Filtro anti-retumbo (HPF 80 Hz)**, **Mono** y **Limitador (`-0.5 dBFS`)** anti-saturación.
- **Laboratorio Experimental:** *Calidez armónica*, *Cuerpo grave*, *De-Esser* (suaviza las "S"), *Pitch* en tiempo real (`-6` a `+6 st`), *Reverb de sala* y *Modo Radio / Comms*.
- **Perfiles personalizables:** Desplegable para cambiar, **crear** tus propios perfiles, **eliminar** los que no necesites y **exportar / importar en JSON**.
- **Atajos globales seguros:** Silencia el micrófono (`Ctrl+Shift+M`) o cambia al siguiente perfil (`Ctrl+Shift+P`) desde cualquier juego o app usando la API nativa `RegisterHotKey` de Windows (sin hooks de teclado de bajo nivel). Incluye cambio automático de perfil opcional por aplicación (desactivado por defecto).
- **Segundo plano ultraligero + Instancia única:** Al cerrar a la bandeja del sistema, la interfaz gráfica se libera por completo y solo queda activo el motor de audio (~5–6 MB de memoria privada). Si vuelves a abrir la app, recupera la ventana existente sin duplicar procesos.
- **Actualizaciones desde la app:** Botón **Buscar actualizaciones** en *Ajustes* + comprobación automática en segundo plano con actualización en 1 clic desde GitHub Releases.

---

## Cómo empezar en 2 minutos (Windows 10 / 11)

1. Descarga el archivo `.zip` portable desde [**Releases**](https://github.com/Alesimm/KoraMic/releases), descomprímelo y abre `KoraMic.exe`.
2. *(Para usar tu voz mejorada en Discord, OBS o juegos)* Instala un cable virtual de audio compatible (1 entrada / 1 salida) y selecciónalo en **Salida → Bus B (Korabus)**.
3. Sigue el asistente rápido de bienvenida para elegir tu micrófono físico (**Entrada**), tus auriculares (**Bus A**) y tu perfil inicial.
4. En **Discord / Zoom / Juegos**, elige el dispositivo virtual de salida como tu micrófono de entrada.

---

## Compilar desde el código fuente

Requisitos: **Rust** (`stable`), **Node.js 20+** y **WebView2 Runtime** (incluido por defecto en Windows 10/11).

```powershell
# 1. Instalar dependencias del frontend
npm install

# 2. Ejecutar pruebas unitarias del motor de audio
cargo test --manifest-path src-tauri/Cargo.toml

# 3. Compilar ejecutable de producción con interfaz embebida
npm run build
cargo build --release --manifest-path src-tauri/Cargo.toml --features custom-protocol
```

---

## Hoja de Ruta

- [x] **`v0.5.0` — Base sólida:** Consola Claro/Oscuro, Modo Guía, Perfiles personalizables, Panel 2D de Tono, EQ 3 bandas, Noise Gate con caída ajustable, Laboratorio Experimental y actualizador automático.
- [x] **`v0.6.0` — Limpieza neuronal:** Supresión de ruido inteligente en tiempo real (RNNoise en Rust puro) y detección automática mejorada de puertos virtuales.
- [x] **`v0.7.0` — Laboratorio avanzado:** De-Esser, control de Pitch en tiempo real, Reverb de sala y exportar/importar perfiles en JSON.
- [x] **`v0.8.0` — Atajos globales:** Teclas rápidas seguras para silenciar o cambiar de perfil sin salir de tus juegos + cambio automático opcional (desactivado por defecto).
- [x] **`v1.0.0` — Lanzamiento estable:** Animación de bienvenida centrada, asistente inicial de 30 segundos y release estable para Windows 10/11.
- [ ] **`v1.1+` — Mezclador del sistema:** Canales independientes para controlar música, navegador, juegos y llamadas.

---

## Licencia

Distribuido bajo licencia **MIT**. Consulta [LICENSE](LICENSE) para más detalles.
