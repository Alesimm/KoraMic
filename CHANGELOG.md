# Changelog

Todos los cambios relevantes de **Kora Mic** se documentan aquí siguiendo [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y versionado semántico.

## [1.2.0] — 2026-12-30

### Añadido
- Las actualizaciones se comprueban con la huella SHA-256 publicada antes de instalarse; una descarga alterada se descarta.
- Política de seguridad de contenido en la interfaz: solo se ejecuta código propio.
- Revisión automática del código (`clippy`) en cada cambio.

### Corregido
- **Icono de bandeja:** rediseñado en estilo linograbado con márgenes equilibrados y empaquetado multisize (`16–256 px`); ahora se carga al tamaño exacto de la barra de Windows (`SM_CXSMICON`) para verse nítido en cualquier DPI.
- **Mezclador:** todas las aplicaciones aparecían agrupadas como *Sonidos del sistema*; ahora cada una tiene su canal.
- **Silenciar** corta también las colas de *Reverb* y *Pitch*, que antes seguían sonando y podían reaparecer al reactivar el micrófono.
- **Supresión IA** con intensidad menor al 100 %: la señal original se alinea con la procesada (se elimina una coloración de la voz por 20 ms de desfase).
- Chasquidos al mover *EQ*, *Tono*, *Reverb*, volúmenes de bus o al conmutar *Radio*, *Corte grave*, *Supresión IA* y *Original A/B*: ahora todo cambia con un fundido breve.
- *Calidez* ya no sube el volumen de golpe al activarse.
- Los arcos de color de las perillas no llegaban a dibujarse.
- *Restaurar base* ya no borra tus perfiles propios y aplica de verdad el sonido de *Mi voz*.
- Importar un perfil ya no cambia el silencio ni los volúmenes de los buses.
- Reconexión de audio: sigue reintentando tras un fallo, cubre los auriculares y vuelve a tu dispositivo cuando lo conectas de nuevo.
- Los avisos ya se ven dentro de *Configuración* y la barra del *Modo Guía* no tapa controles.
- Ajustes guardados de forma atómica; un archivo dañado se conserva como `settings.corrupto.json`.
- Actualizador: solo acepta direcciones oficiales y funciona con rutas con acentos o corchetes.
- Un dispositivo desconectado ya no deja el selector vacío ni se guarda como tal.
- Menú de bandeja sincronizado con el perfil activo y sin riesgo de bloqueo al cambiarlo en segundo plano.

### Cambiado
- Contraste de texto mejorado en Claro y Oscuro, foco visible, etiquetas para lector de pantalla y respeto a *reducir movimiento*.
- El botón `HPF` pasa a llamarse **Corte grave**; textos sin jerga técnica.
- Borrar un perfil pide confirmación y los atajos repetidos se avisan.
- El *Mezclador* recuerda el dispositivo elegido y consume menos.

## [1.1.0] — 2026-12-28

### Añadido
- **Mezclador de audio del sistema:** nueva pestaña *Mezclador* para controlar volumen, silencio y nivel en vivo de cada aplicación (juegos, música, navegador, llamadas y sonidos del sistema) más volumen maestro, restablecimiento al `100 %` y acceso directo al ruteo de Windows.
- **Auto-ajustar (4 s):** calibra automáticamente la Ganancia y el Umbral del Noise Gate según el ruido de fondo y el volumen real de tu voz.
- **Probar 5 s en memoria:** graba hasta 5 segundos sin escribir archivos en disco y los reproduce en tus auriculares (Bus A) para escuchar tu voz real.
- **Original A/B:** compara al instante tu voz sin efectos contra tu voz procesada manteniendo la misma ganancia.
- **Reconexión automática USB:** detecta errores o desconexiones de micrófono y reinicia el ruteo automáticamente.
- **Bandeja mejorada:** tooltip vivo con el perfil activo / estado de silencio y submenú *Perfiles de voz*.
- **Accesibilidad:** navegación por teclado en pestañas (`ArrowLeft`/`ArrowRight`/`Home`/`End`), perillas, faders y panel 2D de Tono.
- **Release CI:** empaquetado y subida automática del `.zip` portable para el actualizador integrado.

### Cambiado
- **RNNoise universal:** ahora funciona en cualquier frecuencia de muestreo (`44.1 / 48 / 96 kHz`) gracias al remuestreador streaming sin asignaciones.
- **De-Esser de banda dividida:** atenúa únicamente las sibilancias (~6.2 kHz) preservando graves y vocales.
- **Limitador suave C¹-continuo** (`-1.0 dBFS` knee / `-0.2 dBFS` techo) y detección precisa de saturación real.
- **Pitch Shifter adaptable** a la frecuencia de muestreo (~22 ms constantes).
- **Peak-Hold real** en los medidores de salida con caída suave (~14 dB/s).
- **Enumeración nativa de procesos** (`ToolHelp32`) en lugar de ejecutar `tasklist.exe` cada 4 s.

## [1.0.3] — 2026-12-21

### Añadido
- Atajos globales directos por perfil concreto con grabador interactivo.
- Prioridad (`▲`/`▼`) y retorno opcional al perfil base en *Cambio automático*.
- Toggle de **Iniciar con Windows** y botón **Abrir carpeta de configuración**.
- Control de intensidad para RNNoise e íconos linograbado `K` (bandeja transparente con marco crema).

### Corregido
- `Oír en A` ahora cambia solo el monitor sin cortar Bus B.
- Actualizador filtra versiones preliminares y borradores.
- Tooltip de *Cuerpo grave* corregido a `115 Hz` y pausa de medidores al minimizar.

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
