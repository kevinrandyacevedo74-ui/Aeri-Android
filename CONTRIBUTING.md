# Contribuir a Aeri Android

Antes de abrir una incidencia, busca si ya existe en [Aeri-Android](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/issues). Indica la versión del APK, el dispositivo, la versión de Android y los pasos para reproducir el problema. Para fallos de reproducción, distingue entre música en línea y local, uso con la pantalla encendida o bloqueada y reproducción en primer o segundo plano.

## Cambios de código

1. Revisa la [arquitectura](docs/ARQUITECTURA.md) y las [instrucciones de compilación](android/README.md#compilar-y-verificar).
2. Crea una rama desde `main`. Mantén una finalidad por solicitud de cambios. Reutiliza los controles, temas y comportamiento de Aeri, y delimita el código específico de Android.
3. Para textos de la interfaz usa `tr!` y una clave en `locales/en-US/`. Sigue la [guía de traducciones](TRANSLATING.md).
4. Ejecuta las [pruebas de Android](docs/VALIDACION.md), comprueba el resultado en el dispositivo y describe qué verificaste. Si faltó alguna prueba, indícalo.
5. Sigue las [reglas del proyecto original](CONTRIBUTING.desktop.md) para el código compartido, incluidos `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked` y una ejecución de la aplicación antes de enviar una solicitud.

Los problemas específicos de Android se registran en este repositorio. Las guías de escritorio conservadas documentan el proyecto original y sus propios canales.

Revisa los archivos antes de enviarlos. Las claves de firma, los APK de desarrollo, los directorios de compilación y los datos personales deben permanecer fuera de los commits.
