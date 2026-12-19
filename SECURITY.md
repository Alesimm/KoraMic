# Seguridad y Privacidad

## Privacidad

- **100 % local:** Kora Mic procesa tu voz exclusivamente en tu equipo. No envía audio, métricas ni telemetría a ningún servidor.
- **Solo conexiones de actualización:** la única petición de red que realiza la app es consultar las versiones públicas en `api.github.com/repos/Alesimm/KoraMic/releases` cuando comprueba actualizaciones.

## Compatibilidad con juegos y sistemas anti-cheat

- Kora Mic funciona completamente en **espacio de usuario** usando la API oficial de audio de Windows (**WASAPI** vía `cpal`).
- Los atajos globales utilizan exclusivamente la API estándar **`RegisterHotKey`** de Windows (sin hooks de teclado de bajo nivel ni inyección de procesos).
- No incluye drivers kernel propios ni modifica archivos del sistema o de juegos.

## Reportar una vulnerabilidad

Si detectas un problema de seguridad, por favor abre un reporte privado en la pestaña **Security → Advisories** del repositorio de GitHub o contacta directamente al mantenedor antes de publicarlo.

| Versión | Soportada |
| --- | --- |
| `1.0.x` | ✅ Sí |
| `< 1.0.0` | ❌ No |
