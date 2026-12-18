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

## Qué incluye `v0.3.0` (Diseño Minimalista Claro/Oscuro + Modo Guía)

1. **Diseño minimalista nativo en Modo Claro por defecto + Modo Oscuro (`984 × 598`, cero scroll)**:
   - Barra superior limpia con marca propia (`Kora Mic`), selector de perfiles rápidos (`Mi voz`, `Natural`, `Discord`, `Reunión`, `Radio`), **Modo Guía** interactivo y menú desplegable de **Ajustes**.
   - **Arranque instantáneo (~250 ms):** la interfaz abre al instante mientras el motor de audio detecta dispositivos en segundo plano, con animaciones suaves y cero texto técnico innecesario.
2. **Modo Guía interactivo (`Guía`)**:
   - Actívalo desde la barra superior o en **Ajustes** y pasa el ratón por cualquier control para leer en español sencillo exactamente qué hace y cómo escucharte en vivo con **Oír en A**.
3. **Motor vocal mejorado y audible al instante**:
   - **Panel 2D de Tono** con rango vocal amplio (`±11 dB` en `190 Hz / 2.6 kHz / 5.2 kHz`) para notar inmediatamente cada movimiento entre *Cálido*, *Brillo*, *Presencia* y *Suave*.
   - **Ecualizador de 3 bandas** (`Graves`, `Medios`, `Agudos`), **Dinámica**, **Umbral del gate**, **Noise gate**, **Limitador `-0.5 dB`**, **HPF**, **Mono** y pestaña **Experimental** (*Calidez*, *Cuerpo grave*, *Modo Radio*).
   - **Doble Bus independiente:** `Monitor (Bus A)` para escucharte en tus auriculares y `Korabus (Bus B)` para enviar tu voz procesada a Discord, juegos o reuniones.
4. **Instancia única + Modo Bandeja + 4 Íconos grabados en tinta con sello K rojo**:
   - Protección nativa `single-instance` (sin íconos duplicados en la bandeja) y liberación total de WebView al cerrar a la bandeja (~6 MB privados).
   - 4 íconos estilo grabado en tinta sobre fondo negro con el sello rojo **K** (*Kora Estudio*, *Kora Resonancia*, *Kora Creciente* y *Kora Pulso*) intercambiables en 1 clic desde la pestaña **Íconos**.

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
