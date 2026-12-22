<div align="center">
  <img src="assets/icon/icon.png" alt="Icono de Aeri" width="96">
  <h1>Aeri Android</h1>
  <p><strong>El cliente de YouTube Music de Aeri, adaptado a teléfonos y tablets Android.</strong></p>
  <p>
    <img alt="Android 9 o superior" src="https://img.shields.io/badge/Android-9%2B-3DDC84?style=flat-square">
    <img alt="Arquitectura ARM64" src="https://img.shields.io/badge/ABI-arm64--v8a-464656?style=flat-square">
    <img alt="Versión experimental 0.5.0-android.9" src="https://img.shields.io/badge/experimental-0.5.0--android.9-9B5DE5?style=flat-square">
    <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-GPL--3.0--only-246A91?style=flat-square" alt="GPL-3.0-only"></a>
  </p>
  <p>
    <a href="https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/Aeri-Android-arm64.apk"><img alt="Descargar APK de Aeri Android para ARM64" src="https://img.shields.io/badge/Descargar_APK-ARM64-238636?style=for-the-badge&amp;logo=android&amp;logoColor=white"></a>
  </p>
  <p>
    <a href="https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases">Todas las descargas</a> ·
    <a href="#instalación">Instalación</a> ·
    <a href="CHANGELOG.md">Versiones</a> ·
    <a href="docs/ARQUITECTURA.md">Arquitectura</a> ·
    <a href="android/README.md">Guía técnica</a> ·
    <a href="CONTRIBUTING.md">Contribuir</a>
  </p>
</div>

Aeri Android es una adaptación independiente de [Aeri de grapedjuice](https://github.com/grapedjuice/ytm-rs). Reutiliza el reproductor, el cliente de YouTube Music y la interfaz de escritorio escrita en Rust. La capa de Android conecta esos componentes con la pantalla táctil, la sesión multimedia y el almacenamiento del dispositivo.

> [!IMPORTANT]
> **Alcance de la verificación.** Hay una compilación ARM64 verificada y pruebas automatizadas de componentes. La autenticación, la reproducción en línea, el funcionamiento con la pantalla bloqueada y la fluidez requieren validación en dispositivos reales. Algunas integraciones de escritorio siguen pendientes.

## Novedades de Aeri Android 9

La versión `0.5.0-android.9` incorpora la comprobación de actualizaciones. [Cómo actualizar Aeri](#instalación).

- En **Ajustes → Descargas → Carpeta de descargas → Cambiar**, elige la memoria interna o una unidad que Android permita usar. Escribe una ruta como `Favoritas/2026`. Los archivos anteriores se quedan donde estaban. Las carpetas pertenecen a Aeri y Android puede borrarlas si desinstalas la aplicación.
- En **Descargas**, elige **Mejor original** para guardar AAC u Opus de la mayor calidad compatible que ofrezca la fuente. Es el ajuste inicial de una instalación nueva. Al actualizar se conserva el formato anterior. Elegir MP3 explícitamente permite mantener la conversión.
- Con datos móviles se pide permiso para cada descarga o lote. Si cambia la conexión a datos durante una descarga sin autorización, vuelve a iniciarla para confirmarla. Por Wi-Fi se mantiene únicamente el aviso habitual de listas muy grandes.
- En **Ajustes → Reproducción**, el ahorro de datos móviles mantiene audio, letras y portadas estáticas. Al volver al Wi-Fi, reaparecen los controles de vídeo según la configuración anterior.
- Con el buscador vacío, el **micrófono** abre el dictado del sistema. El servicio de voz instalado puede procesar el audio en línea. Los **auriculares** conservan el reconocimiento de canciones del entorno. Con texto escrito, pulsa la lupa o Buscar en el teclado.
- Inicio y la pantalla bloqueada permiten seguir escuchando. Al retirar Aeri de Recientes, el servicio de reproducción detiene la sesión cuando Android le entrega el evento de cierre.
- **Ajustes → Acerca de → Actualizaciones** permite consultar GitHub. Android programa una consulta cada siete días con Wi-Fi e Internet. Aeri avisa de las versiones posteriores y solicita confirmación antes de descargar e instalar.

## Novedades de Aeri Android 8

- **Buscador.** El campo conserva el foco y la posición al abrir el teclado. Puedes enviar la consulta con **Buscar** en el teclado o tocando la lupa después de escribir.
- **Desplazamiento.** Las páginas mantienen la animación al levantar el dedo. Inicio evita calcular las tarjetas que quedan fuera de la vista y deja de evaluar las animaciones terminadas.
- **Vídeo.** Toca la imagen para mostrar los controles. Puedes pausar, cambiar de pista, desplazarte por la canción, abrir la ventana flotante o activar la pantalla completa. También puedes tocar dos veces la imagen fuera de los botones para entrar y salir de la pantalla completa.
- **Ventana flotante (PiP).** Aeri ajusta la imagen al cambiar de tamaño. En Android 12 o posterior, prueba a pellizcar la ventana o a tocarla dos veces. Android y el fabricante determinan qué gestos y tamaños están disponibles.

### Márgenes y botones de la versión 7

El reproductor del teléfono usa botones más grandes y reparte los controles en función del espacio disponible. Las barras del sistema comparten el fondo de Aeri. El contenido empieza debajo del reloj o de la cámara, según cuál ocupe más espacio. En la parte inferior, el modo por gestos reserva una franja corta y el modo por botones conserva la altura de la barra de Android. Al girar, se tienen en cuenta las barras laterales.

### Cambios incluidos desde la prueba 6

En teléfonos, el selector **Canción/Vídeo** se sitúa arriba del reproductor. Las pestañas comparten una fila y el menú de tres puntos incluye la información de calidad y la pantalla completa. La búsqueda combina resultados generales y de canciones. Puedes seguir desplazándote para cargar más resultados cuando YouTube Music los ofrece.

La opción **Reconocer canción** solicita acceso al micrófono para identificar música del entorno. Aeri calcula una huella acústica en el dispositivo y la envía al servicio no oficial de Shazam. Consulta YouTube Music para encontrar la pista. La grabación se detiene al salir de primer plano. Puedes denegar el permiso y seguir usando el resto de Aeri.

## Cómo moverte por Aeri

En el teléfono, toca **Inicio**, **Explorar** o **Biblioteca** en la barra inferior. Desliza las filas de portadas y las pestañas de la biblioteca hacia los lados. El menú superior sigue dando acceso a las listas y los ajustes.

Al reproducir una canción, toca la carátula o desliza el reproductor hacia arriba para abrir la vista completa. **Más** despliega los controles adicionales. Para volver a la barra compacta, toca **Más** de nuevo o usa Atrás. En horizontal, si hay espacio, la canción y los accesos comparten una fila. Las tablets con suficiente espacio conservan el panel lateral y los controles completos.

## Qué incluye

| Área | Comportamiento en Android |
| --- | --- |
| Inicio y navegación | Filtros desplazables, portadas en columnas según el espacio disponible y panel lateral en tablets con suficiente ancho y alto. |
| Pantalla | Márgenes para la cámara, las barras del sistema, el teclado y la navegación por gestos o botones. Redistribución al girar el dispositivo. |
| Música | Búsqueda, biblioteca, listas, cola, reproducción aleatoria, repetición, letras y temas del proyecto original. |
| Segundo plano | La cola procesa el final de las pistas y las órdenes multimedia aunque Android suspenda el dibujo de la ventana. |
| Notificación | Carátula asociada a la pista, reproducción, pausa, anterior, siguiente, desplazamiento y saltos de 10 segundos. Cada fabricante decide qué controles muestra. |
| Vídeo | Decodificación H.264 con MediaCodec cuando el dispositivo la admite, respaldo con OpenH264 y modo imagen en imagen. |
| Archivos | Descargas en el almacenamiento de la app e importación y exportación con el selector de documentos de Android. |

### Límites de la adaptación

Google puede rechazar el acceso desde una vista WebView. Los contenidos que dependen del ejecutable de escritorio de yt-dlp pueden fallar. Sing, Discord IPC, la captura de audio del sistema y algunas integraciones de ventanas siguen sin adaptación completa. Quitar Aeri de recientes o forzar su cierre puede detener el audio. Consulta el [detalle de compatibilidad](android/README.md#integraciones-y-límites-conocidos) antes de instalar.

## Instalación

**Desde la versión 8 o una anterior**, descarga el APK de la versión 9 e instálalo sobre la aplicación existente. Evita desinstalar Aeri para conservar tus ajustes, sesión y descargas. Si ya tienes la prueba 9, el APK publicado es idéntico y puedes omitir este paso.

### Última versión pública

Se necesita **Android 9 o posterior**, un dispositivo **ARM64** con soporte para aplicaciones de 64 bits y **OpenGL ES 3.0**. El paquete es `app.aerimusic.android` y la API objetivo es 35. El código de versión de esta entrega es 9.

1. Pulsa **[Descargar APK para Android](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/Aeri-Android-arm64.apk)** desde el teléfono o la tablet. También puedes elegir una entrega anterior en [Releases](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases) y abrir **Assets**.
2. Abre `Aeri-Android-arm64.apk` en Descargas. Si Android solicita permiso para instalar desde el navegador o el gestor de archivos, concédelo solo si confías en el origen.
3. Pulsa **Instalar** o **Actualizar**. Las versiones 5, 6, 7, 8 y 9 comparten la misma firma de prueba. Una compilación propia con otra firma no se puede actualizar directamente con estos APK.

Cada versión incluye un archivo `SHA256SUMS.txt` para verificar la descarga. Los archivos **Source code** en ZIP y TAR contienen el código para compilar. Desinstalar Aeri puede borrar tus datos y descargas.

### Actualizaciones desde la versión 9

1. Conéctate a una red Wi-Fi con Internet. Abre **Ajustes → Acerca de → Actualizaciones → Comprobar ahora** o espera el aviso semanal. Android puede posponer la tarea si faltan conexión o batería.
2. Si hay una versión posterior, pulsa **Descargar**. Aeri comprueba el tamaño, SHA-256, paquete, versión, compatibilidad y certificado del APK.
3. Si Android lo solicita, permite **Instalar aplicaciones desconocidas** para Aeri. Vuelve al instalador y pulsa **Actualizar**. Puedes retirar el permiso después.

Si no hay una publicación más reciente, Aeri indica que ya tienes la última versión. El aviso requiere permiso de notificaciones. Si lo deniegas, puedes consultar la versión dentro de la aplicación.

### Compilar desde el código

En Linux x86-64, prepara Rust estable, JDK 17 o 21, el SDK de Android con la plataforma 35, Build Tools 35.0.0, NDK r27d y las [dependencias de compilación](android/README.md#compilar-y-verificar). Ajusta las rutas de tu instalación.

```bash
git clone https://github.com/kevinrandyacevedo74-ui/Aeri-Android.git
cd Aeri-Android
rustup target add aarch64-linux-android
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.3.13750724"
export LIBCLANG_PATH=/usr/lib/llvm-19/lib
./android/build.sh
python3 android/verify.py
```

El script genera `target/android/Aeri-arm64-debug.apk` y usa una clave local de prueba. Conserva una copia privada de esa clave para tus propias actualizaciones. Las claves de firma quedan fuera de Git.

Con un dispositivo autorizado para depuración USB puedes instalar y abrir la app desde el equipo de desarrollo.

```bash
adb install -r target/android/Aeri-arm64-debug.apk
adb shell am start -W -n app.aerimusic.android/.AeriActivity
```

## Pruebas y rendimiento

Para esta entrega se ejecutan **104 pruebas de Rust** y comprobaciones Java de red, actualizaciones, carpetas, teclado, márgenes, carátulas, sesión y cambio de icono. En una simulación de Inicio con 80 secciones, al desplazarse a la mitad se recalcularon 4 tras la medición inicial. La altura de la página se mantuvo. Este dato mide trabajo de distribución en la simulación. La tasa de fotogramas y el consumo de batería se miden en el teléfono.

- [Resultados y alcance de las pruebas](docs/VALIDACION.md)
- [Pruebas para teléfonos y tablets](android/README.md#validación-pendiente-en-dispositivo)
- [Informar de un problema](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/issues/new/choose)

## Estructura del proyecto

| Ruta | Contenido |
| --- | --- |
| [android/](android/) | Manifiesto, actividad, servicio multimedia, recursos, empaquetado y verificación. |
| [src/android/](src/android/) | Comunicación entre Rust y Android mediante JNI, archivos y sesiones. |
| [src/ui/](src/ui/) | Pantallas, temas, cola, comportamiento táctil y distribución adaptable. |
| [src/](src/) | Audio, vídeo, cliente de YouTube Music, datos y lógica compartida. |
| [assets/](assets/) · [locales/](locales/) | Iconos, fuentes, recursos y traducciones. |
| [vendor/](vendor/) | Dependencias con modificaciones locales, incluido el bucle de eventos de Android. |
| [server/](server/) · [lyrics-server/](lyrics-server/) | Servicios auxiliares del proyecto base. |
| [site/](site/) · [linux/](linux/) · [macos/](macos/) · [installer/](installer/) | Sitio y distribución de escritorio originales, conservados como referencia. |
| [docs/upstream/github/](docs/upstream/github/) | Plantillas y automatizaciones de escritorio archivadas fuera de GitHub Actions. |

## Origen y licencia

La adaptación parte de [Aeri 0.5.0, revisión 9029758](https://github.com/grapedjuice/ytm-rs/commit/9029758d54691e3540fad7bff7286d135a4a01bb). El historial local recoge la importación de esa base y las cuatro entregas de Android. La autoría y el historial anterior se pueden consultar en el [repositorio original](https://github.com/grapedjuice/ytm-rs). Se conservan la [documentación de escritorio y sus créditos](README.desktop.md#license) y los avisos de terceros.

El código de Aeri se distribuye bajo [GNU GPL versión 3](LICENSE). Este proyecto es independiente de Google y YouTube. Los nombres y marcas pertenecen a sus respectivos titulares.

[Privacidad](PRIVACY.md) · [Seguridad](SECURITY.md) · [Traducciones](TRANSLATING.md)
