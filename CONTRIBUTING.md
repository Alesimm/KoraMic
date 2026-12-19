# Contribuir a Kora Mic

¡Gracias por tu interés en mejorar **Kora Mic**! Cualquier reporte de error, idea de función o Pull Request es bienvenido.

## Requisitos de desarrollo

- **Windows 10 / 11 (x64)**
- **Rust** (`stable`)
- **Node.js 20+**
- **WebView2 Runtime** (preinstalado en Windows 10/11)

## Primeros pasos

```powershell
# Clonar el repositorio
git clone https://github.com/Alesimm/KoraMic.git
cd KoraMic

# Instalar dependencias del frontend
npm install

# Ejecutar en modo desarrollo
npm run tauri dev
```

## Verificación antes de abrir un Pull Request

```powershell
# Compilar y comprobar tipos del frontend
npm run build

# Ejecutar pruebas unitarias del motor de audio
cargo test --manifest-path src-tauri/Cargo.toml
```

## Guías rápidas

- **Interfaz en español claro:** evita tecnicismos innecesarios en textos visibles para el usuario.
- **Mínimo consumo en segundo plano:** cualquier nueva función en segundo plano debe ser ligera y preferiblemente opcional/desactivada por defecto.
- **Seguridad ante todo:** no introduzcas drivers propios no firmados, hooks de teclado de bajo nivel ni telemetría.
- **Commits claros:** usa prefijos como `feat:`, `fix:`, `docs:`, `refactor:` o `chore:`.

## Reportar errores o sugerir ideas

Usa las plantillas de [Issues](https://github.com/Alesimm/KoraMic/issues) para incluir tu versión de Kora Mic, versión de Windows y pasos para reproducir el problema.
