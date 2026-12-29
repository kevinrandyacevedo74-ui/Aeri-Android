<div align="center">
  <img src="assets/icon/icon.png" alt="Icono de Aeri" width="96">
  <h1>Aeri Android</h1>
  <p><strong>El cliente de YouTube Music de Aeri, adaptado a teléfonos, tablets, Android TV y Google TV.</strong></p>
  <p>
    <img alt="Android 9 o superior" src="https://img.shields.io/badge/Android-9%2B-3DDC84?style=flat-square">
    <img alt="TV ARM32 y ARM64" src="https://img.shields.io/badge/TV-ARM32%20%2B%20ARM64-464656?style=flat-square">
    <img alt="Versión 9.0.2" src="https://img.shields.io/badge/versión-9.0.2-9B5DE5?style=flat-square">
    <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-GPL--3.0--only-246A91?style=flat-square" alt="GPL-3.0-only"></a>
  </p>
  <p>
    <a href="https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/Aeri-Android-arm64.apk"><img alt="Descargar Aeri para teléfonos y tablets" src="https://img.shields.io/badge/Teléfonos_y_tablets-ARM64-238636?style=for-the-badge&amp;logo=android&amp;logoColor=white"></a>
    <a href="https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/Aeri-Android-TV.apk"><img alt="Descargar Aeri para Android TV y Google TV" src="https://img.shields.io/badge/Android_TV_y_Google_TV-ARM32_%2B_ARM64-6D42B8?style=for-the-badge&amp;logo=android&amp;logoColor=white"></a>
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

Aeri Android es una adaptación independiente de [Aeri de grapedjuice](https://github.com/grapedjuice/ytm-rs). Reutiliza el reproductor, el cliente de YouTube Music y la interfaz de escritorio escrita en Rust. La capa de Android conecta esos componentes con la pantalla táctil, el mando del televisor, la sesión multimedia y el almacenamiento del dispositivo.

> [!IMPORTANT]
> **Alcance de la verificación.** Hay pruebas automatizadas de los dos instaladores y sus componentes. La autenticación, la reproducción en línea, el funcionamiento con la pantalla bloqueada y la fluidez requieren validación en dispositivos reales. Algunas integraciones de escritorio siguen pendientes.

## Aeri Android 9.0.2

- **Teclado en TV.** El editor se mantiene oculto al abrir la aplicación. Para escribir, selecciona el buscador con el mando y pulsa **OK**. Al cerrarlo, el teclado libera el foco.
- **Pantalla negra.** Aeri vuelve a dibujar al recuperar el foco o cambiar el área visible. Descarta los márgenes transitorios que cubrirían toda la ventana.
- **Compatibilidad gráfica.** Cuando el controlador entrega un contexto OpenGL ES 2, Aeri dibuja la interfaz con índices de 16 bits y usa el degradado existente. Los equipos que entregan OpenGL ES 3 conservan los efectos habituales.
- **Arranque en Android TV.** Se ajustó la comprobación de precisión de OpenGL ES que provocaba el error `P0001` en algunos controladores. El cambio conserva la selección de precisión y el diseño de Google TV.
- **Almacenamiento.** Aeri comprueba su carpeta privada antes de iniciar los servicios. Si Android omite la ruta nativa, se consulta la carpeta de la actividad.
- **Edición para TV.** La búsqueda funciona por texto con el mando y el teclado del sistema. Se retiran las descargas de música, el dictado, el reconocimiento de audio y el permiso de micrófono. Se mantienen las actualizaciones de la aplicación. El APK móvil conserva estas funciones.
- **Android TV y Google TV** tienen un instalador propio con bibliotecas ARM de 32 y 64 bits. Los teléfonos y tablets conservan el APK ARM64. Ambas ediciones comparten el código Rust, el identificador de aplicación y la firma. En el APK de TV, Aeri ajusta la escala a la superficie HD, Full HD o 4K y deja espacio para el recorte de los bordes.
- **Mando a distancia**. Las flechas mueven un marco blanco con borde negro entre los controles. Pulsa **OK** para seleccionar. En una barra deslizante, mantén **OK** y usa las flechas para ajustar el valor. **Atrás** cierra el panel o vuelve a la pantalla anterior. **Inicio** abre el menú del televisor.
- **Rendimiento**. En TV, las pantallas estáticas actualizan el progreso como máximo cinco veces por segundo. El mando, el vídeo y las letras animadas pueden solicitar imágenes antes.

### Funciones de la versión 8

- **Bluetooth** — Aeri consulta la frecuencia de salida multimedia que comunica Android. Desde Android 13 también puede usar las frecuencias declaradas por la salida Bluetooth activa. Android sigue eligiendo el códec. Si la ruta no admite el formato solicitado, Aeri recurre a la configuración compatible del dispositivo.
- **Continuidad** — La salida predeterminada permite que Android ajuste el búfer si los datos llegan tarde. La reserva de audio pasa de 80 a 120 ms. Aeri atenúa los picos que saturarían la señal y suaviza la transición al silencio y el regreso del audio si se agota la reserva.
- **Actualizaciones** — En **Ajustes → Acerca de → Actualizaciones** puedes abrir la última publicación en GitHub. El aviso de nueva versión también enlaza a la publicación detectada. La descarga muestra el porcentaje y puede continuar desde el último tramo guardado si se interrumpe el Wi-Fi y el servidor acepta la reanudación.

### Funciones de la versión 7

- **Batería** — Cuando la aplicación deja de tener una superficie visible, Aeri detiene el vídeo, la portada animada y el visualizador. El audio sigue en segundo plano y el vídeo continúa en el minirreproductor visible. Al pausar, la salida local se libera tras cinco segundos de inactividad.
- **Interfaz** — Si solo cambian el tiempo y la barra de progreso, Aeri ajusta la frecuencia de dibujo al ancho de la pantalla, la duración y la velocidad de reproducción. Los gestos y las animaciones pueden pedir un fotograma en cualquier momento.
- **Datos móviles** — Durante la reproducción, Aeri carga el audio por tramos cerca de la posición actual. Así puede evitar transferir partes que saltas. Se mantienen la calidad elegida, la reproducción con Wi-Fi, las descargas completas y el ajuste de ahorro de datos.

### Funciones de la versión 6

- **Canciones y playlists en móviles y tablets** — Abre el menú de una canción y pulsa **Descargar**. En una playlist, toca la flecha de descarga para guardar la lista completa. Aeri solicita la mejor calidad original disponible para tu cuenta y la fuente. Consulta el progreso y las canciones guardadas en **Biblioteca → Descargas**.
- **Carpeta de destino en móviles y tablets** — En la primera descarga elige una carpeta en el selector de Android y pulsa **Usar esta carpeta**. Puedes cambiarla en **Ajustes → Descargas → Cambiar**. Las canciones ya guardadas conservan su ubicación. Con datos móviles, Aeri pide confirmación antes de descargar.
- **Buscador de playlists** — Aeri dibuja la consulta, el cursor y la selección dentro del campo mientras escribes. Android sigue gestionando el teclado y las acciones de copiar y pegar.
- **Reproducción** — Un hilo prepara una pequeña reserva de audio para reducir los cortes breves. La reproducción tiene prioridad sobre las descargas de música.

Android controla las carpetas disponibles. Si no puedes seleccionar una ubicación, crea una subcarpeta dentro de Música. Descarga únicamente contenido que tengas autorización para guardar.

### Funciones de la versión 5

- **Búsqueda en playlists** — Escribe partes del título, del artista o del álbum en cualquier orden. Por ejemplo, «feid cancion» encuentra «Canción» de Feid. El filtro incluye las listas de canciones guardadas y favoritas. El contador muestra los resultados de la lista actual y las sugerencias vuelven al borrar la consulta.
- **Ahorro de datos** — En Inicio, un círculo lleno indica «Activado» y uno vacío indica «Desactivado». Cambia la opción en **Ajustes → General → Red**. Aeri conserva tu preferencia y empieza con el ahorro desactivado en instalaciones nuevas.
- **Una sola cuenta** — En **Ajustes → Cuenta**, al iniciar sesión en Spotify o YouTube Music se cierra la sesión del otro servicio en Aeri. Si la nueva autenticación falla, conservas la anterior. Si antes tenías ambas conectadas, al actualizar se conserva YouTube Music por ser el servicio de reproducción.
- **Conexión y fluidez** — Si cambia la red durante una lectura de audio, Aeri puede volver a pedir el bloque pendiente en la nueva conexión. El buscador reutiliza los datos de la lista entre pulsaciones y Ajustes evita copiar la biblioteca de Spotify al dibujar la cuenta.

**Importación de Spotify.** Con YouTube Music conectado puedes importar listas mediante enlaces públicos desde **Conexiones**. Las transferencias privadas que requieren acceso simultáneo a los dos servicios quedan limitadas por el uso de una sola cuenta.

## Uso de la aplicación

- En teléfonos y tablets, con el buscador vacío, el **micrófono** abre el dictado del sistema. El servicio de voz instalado puede procesar el audio en línea. Los **auriculares** conservan el reconocimiento de canciones del entorno. Con texto escrito, pulsa la lupa o Buscar en el teclado.
- Inicio y la pantalla bloqueada permiten seguir escuchando. Al retirar Aeri de Recientes, el servicio de reproducción detiene la sesión cuando Android le entrega el evento de cierre.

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
| Archivos | Reproducción de archivos guardados e importación y exportación con el selector de documentos de Android. |

### Límites de la adaptación

Google puede rechazar el acceso desde una vista WebView. Los contenidos que dependen del ejecutable de escritorio de yt-dlp pueden fallar. Sing, Discord IPC, la captura de audio del sistema y algunas integraciones de ventanas siguen sin adaptación completa. Quitar Aeri de recientes o forzar su cierre puede detener el audio. Consulta el [detalle de compatibilidad](android/README.md#integraciones-y-límites-conocidos) antes de instalar.

## Instalación

Si ya tienes Aeri con la misma firma, instala la versión 9 encima con Wi-Fi y pulsa **Actualizar**. Se conserva la identidad del paquete. Desinstalar Aeri puede eliminar tu sesión y tus descargas privadas.

### Última versión pública

Se necesita **Android 9 o posterior** y **OpenGL ES 3.0**. En móviles se requiere ARM64. Para TV se admite ARM de 32 o 64 bits. El paquete es `app.aerimusic.android` y la API objetivo es 35. La versión visible es **9.0.2** y su código interno es 19.

### Instalación en teléfonos y tablets

1. Pulsa **[Descargar APK para teléfonos y tablets](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/Aeri-Android-arm64.apk)** desde el teléfono o la tablet. También puedes elegir la versión inicial en [Releases](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases) y abrir **Assets**.
2. Abre `Aeri-Android-arm64.apk` en Descargas. Si Android solicita permiso para instalar desde el navegador o el gestor de archivos, concédelo solo si confías en el origen.
3. Pulsa **Instalar** o **Actualizar**. Una compilación propia con otra firma no se puede actualizar directamente con estos APK.

La edición móvil incluye un archivo `SHA256SUMS.txt` para verificar la descarga. Los archivos **Source code** en ZIP y TAR contienen el código para compilar. Desinstalar Aeri puede borrar tus datos y descargas.

### Instalación en televisores

[Descargar Aeri TV](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/Aeri-Android-TV.apk) · [Verificar SHA-256 para TV](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/SHA256SUMS-TV.txt)

En **Xiaomi Mi TV, Mi Box, TV Stick** y otros equipos con Android TV o Google TV, descarga **Aeri-Android-TV.apk**. El instalador incluye `armeabi-v7a` y `arm64-v8a`. Android elige la arquitectura compatible, incluso si el equipo tiene un procesador de 64 bits y un sistema de 32 bits. Se requieren Android 9 o posterior y OpenGL ES 3.0.

1. Copia el APK al televisor por USB o mediante un gestor de archivos de confianza. Abre el archivo en el televisor.
2. Si Android lo pide, permite instalar aplicaciones desde ese gestor. Puedes retirar el permiso después de la instalación.
3. Abre **Aeri TV** en Aplicaciones. Si ya tienes Aeri 9 instalado, abre el APK de TV manualmente para cambiar de edición. Ambas usan el mismo paquete y ocupan una sola entrada. Conserva la instalación anterior mientras compruebas la firma.

Si Android rechaza el archivo, comprueba el espacio libre, la versión de Android y que la descarga esté completa. Con depuración autorizada, `adb shell getprop ro.product.cpu.abilist` muestra las arquitecturas y `adb install -r Aeri-Android-TV.apk` devuelve el motivo del rechazo. Un error `INSTALL_FAILED_NO_MATCHING_ABIS` indica que Android no encontró bibliotecas compatibles. El acceso al micrófono, el selector de carpetas y la ventana flotante dependen del equipo.

### Actualizaciones por Wi-Fi

Desde la versión 3, Aeri programa una consulta a GitHub cada seis horas. Android puede retrasarla. Aeri solo descarga el APK e inicia la instalación con Wi-Fi validada. Comprueba el SHA-256, la versión, la compatibilidad y la firma. En Android 12 o posterior intenta completar la instalación automáticamente si tiene permiso y el sistema lo admite. En los demás casos aparece un aviso para que confirmes la instalación.

Para comprobarla ahora, abre **Ajustes → Acerca de → Actualizaciones → Comprobar ahora**. Android puede pedirte el permiso **Instalar aplicaciones desconocidas** para Aeri. Solo concédelo si confías en el origen. Puedes retirarlo en los ajustes del sistema. Si deniegas las notificaciones, Aeri podrá avisarte dentro de la aplicación.

### Compilar desde el código

En Linux x86-64, prepara Rust estable, JDK 17 o 21, el SDK de Android con la plataforma 35, Build Tools 35.0.0, NDK r27d y las [dependencias de compilación](android/README.md#compilar-y-verificar). Ajusta las rutas de tu instalación.

```bash
git clone https://github.com/kevinrandyacevedo74-ui/Aeri-Android.git
cd Aeri-Android
rustup target add aarch64-linux-android armv7-linux-androideabi
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.3.13750724"
export LIBCLANG_PATH=/usr/lib/llvm-19/lib
./android/build.sh mobile
python3 android/verify.py
./android/build.sh tv
python3 android/verify.py target/android/Aeri-TV-debug.apk
```

El script genera `target/android/Aeri-arm64-debug.apk` o `target/android/Aeri-TV-debug.apk` y usa una clave local de prueba. Conserva una copia privada de esa clave para tus propias actualizaciones. Las claves de firma quedan fuera de Git.

Con un dispositivo autorizado para depuración USB puedes instalar y abrir la app desde el equipo de desarrollo.

```bash
adb install -r target/android/Aeri-arm64-debug.apk
adb shell am start -W -n app.aerimusic.android/.AeriActivity
```

## Pruebas y rendimiento

Para esta entrega se ejecutan **134 pruebas de Rust** y comprobaciones Java de red, actualizaciones, carpetas, teclado, márgenes, carátulas, sesión y cambio de icono. En una simulación de Inicio con 80 secciones, al desplazarse a la mitad se recalcularon 4 tras la medición inicial. La altura de la página se mantuvo. Este dato mide trabajo de distribución en la simulación. La tasa de fotogramas y el consumo de batería se miden en el teléfono.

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

La adaptación parte de [Aeri 0.5.0, revisión 9029758](https://github.com/grapedjuice/ytm-rs/commit/9029758d54691e3540fad7bff7286d135a4a01bb). La autoría y el historial anterior se pueden consultar en el [repositorio original](https://github.com/grapedjuice/ytm-rs). Se conservan la [documentación de escritorio y sus créditos](README.desktop.md#license) y los avisos de terceros.

El código de Aeri se distribuye bajo [GNU GPL versión 3](LICENSE). Este proyecto es independiente de Google y YouTube. Los nombres y marcas pertenecen a sus respectivos titulares.

[Privacidad](PRIVACY.md) · [Seguridad](SECURITY.md) · [Traducciones](TRANSLATING.md)
