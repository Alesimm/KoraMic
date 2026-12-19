# Changelog

Todos los cambios relevantes de **Kora Mic** se documentan aquí siguiendo [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y versionado semántico.

## [1.0.2] — 2026-12-19

### Cambiado
- Eliminado el botón redundante **Bandeja** de la barra superior y de *Configuración* (cerrar con `×` envía la app a segundo plano cuando esa opción está activa).
- Tamaño de ventana predeterminado ampliado a **Normal (`1120 × 680`)** con espaciado adaptativo.
- Añadido selector de **Tamaño de ventana** en *Ajustes → General* (**Compacto `984×600`**, **Normal `1120×680`**, **Amplio `1280×760`**).

### Corregido
- Eliminado el destello blanco al reabrir desde la bandeja usando color de fondo nativo sincronizado con el tema, script inline de tema antes del primer render y transición suave al mostrarse la ventana.

## [1.0.1] — 2026-12-19

### Añadido
- Vista completa de **Configuración** con barra lateral (*General*, *Audio y sistema*, *Atajos globales*, *Cambio automático*, *Actualizaciones*) sin recortar controles.
- **Grabador interactivo de atajos globales** (captura directa de teclas sin escribir texto manual).
- Panel de **Cambio automático por aplicación / juego** con interruptor y perfil independiente por app, sugerencias rápidas y escaneo de procesos abiertos en Windows.

### Corregido
- Codificación UTF-8 en la consulta de actualizaciones de GitHub desde PowerShell 5.1.

## [1.0.0] — 2026-12-19

### Añadido
- **Pantalla de bienvenida animada** centrada en la pantalla al iniciar desde cero (sincronizada con el tema Claro u Oscuro).
- **Asistente inicial de 30 segundos** en 3 pasos (micrófono con medidor en vivo, salidas Bus A/B con prueba directa y selección de perfil inicial) + opción *Repetir bienvenida*.
- Lanzamiento estable para Windows 10/11 (x64).

## [0.8.0] — 2026-12-19

### Añadido
- Atajos globales seguros con `RegisterHotKey` (`Ctrl+Shift+M` silenciar, `Ctrl+Shift+P` siguiente perfil).
- Infraestructura opcional de cambio automático de perfil (**desactivada por defecto**).

## [0.7.1] — 2026-12-18

### Cambiado
- Faders estilo estudio con escala en dB y perilla con muesca.
- Botones unificados con micro-LED.
- Etiquetas corregidas en el panel 2D de Tono.

## [0.7.0] — 2026-12-18

### Añadido
- **Laboratorio Experimental:** De-Esser, control de Pitch en tiempo real (`-6` a `+6 st`) y Reverb de sala.
- Exportar e importar perfiles en formato JSON.

## [0.6.0] — 2026-12-18

### Añadido
- Supresión de ruido neuronal **RNNoise** en tiempo real en Rust puro (`nnnoiseless`).
- Detección automática mejorada de puertos de audio virtuales.

## [0.5.0] — 2026-12-18

### Añadido
- Comprobador y actualizador automático conectado a GitHub Releases con aviso animado.

## [0.4.1] — 2026-12-18

### Añadido
- Perilla medible de **Caída (Release)** en el Noise Gate (`40–1200 ms`).

## [0.4.0] — 2026-12-18

### Añadido
- Corrección de cálculo de filtros en EQ de 3 bandas (`±18 dB`) y panel 2D de Tono.
- Menú desplegable de perfiles (crear, eliminar y restaurar base).
- Icono principal e icono de bandeja de alta visibilidad.

## [0.3.0] — 2026-12-18

### Añadido
- Diseño minimalista en **Modo Claro** (predeterminado) y **Modo Oscuro**.
- **Modo Guía** interactivo al pasar el ratón por cualquier control.

## [0.2.0] — 2026-12-17

### Añadido
- Instancia única (evita duplicados en bandeja), salida dual Bus A/B y consola horizontal sin scroll.

## [0.1.0] — 2026-12-17

### Añadido
- Primer prototipo funcional en Rust + Tauri v2 para Windows 10/11.
