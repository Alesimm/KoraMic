# KoraMic

**Tu micrófono, con sonido de estudio, cero ruido visual y motor nativo en Rust.**

KoraMic es una alternativa moderna, abierta y ultraligera a consolas complejas como Voicemeeter, pensada para quienes solo quieren que su voz suene clara, cálida y sin saturar en **Discord, juegos, reuniones o streaming** sin tener que descifrar una mesa de mezclas de los años 2000 ni llenar Windows de dispositivos virtuales que no usan.

---

## Por qué existe KoraMic (Comparativa real frente a Voicemeeter)

| Aspecto | Voicemeeter Standard | KoraMic (`v0.1.0`) |
| --- | --- | --- |
| **Enfoque** | Consola multipista general | **100% optimizado para tu voz y micrófono** *(mezcla de sistema planificada para `v1.1+`)* |
| **Motor de audio** | Monolito Win32 (2010–2025) | **Rust puro (`cpal` WASAPI + `ringbuf` lock-free)** |
| **Modo segundo plano** | Mantiene toda la UI residente (~48 MB RAM) | **Destruye la ventana WebView al cerrar a la bandeja**: solo queda el motor Rust activo |
| **Drivers en tu PC** | Instala múltiples dispositivos virtuales VAIO en el kernel | **Cero drivers forzados**: detecta tu micrófono y cualquier cable virtual compatible |
| **Color y Tono** | Panel 2D clásico + perilla *Audibility* | **Pad 2D visual**, compresor vocal, Noise Gate con histéresis, anti-retumbo 80 Hz y limitador real |
| **Licencia** | Donationware cerrado | **Open Source (MIT)**, transparente y auditable |

---

## Qué incluye `v0.2.0` (Consola Nativa de Estudio)

1. **Interfaz de Consola Horizontal sin scroll ni barra de navegador (`980 × 568`)**:
   - Ventana sin bordes de Windows/Edge (`decorations: false`) con barra de título metálica propia, perillas rotatorias táctiles, faders verticales con lectura digital en dB y vúmetro vertical LED de 24 segmentos + pantalla LCD dual `IN / OUT`.
2. **Doble Bus Independiente (`Bus A · Monitor` + `Bus B · KoraBus`)**:
   - **Bus A (Monitor):** tus auriculares con fader y botón `▸ A` para escucharte en vivo al calibrar tu voz.
   - **Bus B (KoraBus):** salida virtual dedicada hacia Discord, OBS o juegos con volumen independiente (`▸ B`) para mantener tu micrófono físico separado y limpio.
3. **Procesamiento DSP en Rust puro (`cpal` + `ringbuf` lock-free)**:
   - **Pad 2D de Color y Tono** (`Cálido ↔ Brillo` / `Suave ↔ Presencia`), **Ecualizador de 3 bandas** (`Graves`, `Medios`, `Agudos`), **Compresor / Dinámica**, **Noise Gate** con umbral ajustable, **Filtro Anti-Retumbo (HPF 80 Hz)**, **Limitador `-0.5 dBFS`** y **Laboratorio Experimental** (*Tube Drive*, *Sub-Grave* y *Modo Radio*).
   - **5 Presets en 1 clic**: *MI VOZ*, *NATURAL*, *DISCORD*, *REUNIÓN* y *RADIO*.
4. **Instancia única + Modo Ligero ("Solo Rust")**:
   - Protección nativa `single-instance`: si KoraMic está corriendo en la bandeja del sistema y lo vuelves a abrir desde el Escritorio, despierta la ventana existente sin duplicar procesos ni íconos.
   - Al pulsar **TRAY** o **✕**, destruye el WebView por completo y deja solo el motor nativo de Rust (~6 MB privados).
5. **5 Íconos vectoriales con la "K" de Kora** intercambiables en vivo (*Kora Steel*, *Kora Fader*, *Kora Brass*, *Kora Stencil* y *Kora Slate*).

---

## Cómo usarlo en Windows 10 / 11

1. Abre **KoraMic** desde el instalador, el ZIP portable o el acceso directo en tu Escritorio.
2. En **Conexiones de Audio**:
   - Selecciona tu **Micrófono** físico.
   - En **Salida para Apps**, elige tu dispositivo virtual (por ejemplo `VB-Cable Input` si deseas enrutar la voz procesada hacia Discord/OBS; o déjalo en *Sin salida virtual* para probar con el medidor y *Escucharme*).
3. Activa **Escucharme** un momento con tus auriculares para afinar tu **Ganancia** y el **Pad 2D** hasta que el medidor se mantenga en verde esmeralda.
4. Cierra la ventana para pasar al **Modo Ligero** en la bandeja del sistema.

---

## Cómo compilar desde el código fuente

Requisitos: **Rust** (`stable`), **Node.js 20+** y **WebView2 Runtime** (incluido en Windows 10/11).

```powershell
# Instalar dependencias del frontend
npm install

# Ejecutar pruebas unitarias del motor DSP en Rust
cargo test --manifest-path src-tauri/Cargo.toml

# Modo desarrollo
npm run tauri dev

# Compilar ejecutable de producción
npm run tauri build
```

---

## Migración desde Voicemeeter (sin romper nada)

Incluimos un script auditable en `scripts/cleanup-voicemeeter.ps1` que corre por defecto en modo `-DryRun` (solo lectura) para revisar procesos, inicio automático y respaldar tus XML antes de desinstalar Voicemeeter:

```powershell
# Ver qué hay sin tocar nada
powershell -ExecutionPolicy Bypass -File scripts/cleanup-voicemeeter.ps1

# Respaldar tus XML y lanzar el desinstalador oficial
powershell -ExecutionPolicy Bypass -File scripts/cleanup-voicemeeter.ps1 -Execute
```

---

## Hoja de Ruta hasta `v1.0.0`

- [x] **`v0.1.0` — Prototipo Funcional**: Motor WASAPI en Rust, DSP en tiempo real, UI minimalista, medidor por colores, modo bandeja "Solo Rust" y 4 íconos.
- [ ] **`v0.2.0` — IA y Limpieza Profunda**: Supresión de ruido neuronal en Rust puro (`nnnoiseless` / RNNoise) y detección automática de dispositivos virtuales.
- [ ] **`v0.3.0` — Laboratorio Experimental**: Ecualizador paramétrico visual, De-Esser, cambio de Pitch/Formantes en tiempo real y perfiles JSON exportables.
- [ ] **`v1.0.0` — Estable Universal**: Asistente de bienvenida de 30s, atajos globales de teclado (Mute/Presets mientras juegas) y arranque opcional con Windows.
- [ ] **`v1.1+` — Mezclador de Sistema**: Canales independientes para juegos, música y navegador.

---

## Licencia

Distribuido bajo licencia **MIT**. Consulta [LICENSE](LICENSE) para más detalles.
