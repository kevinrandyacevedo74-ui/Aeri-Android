<div align="center">
  <img src="assets/icon/icon.png" alt="Icono de Aeri" width="96">
  <h1>Aeri Android</h1>
  <p><strong>El cliente de YouTube Music de Aeri, adaptado a teléfonos y tablets Android.</strong></p>
  <p>
    <img alt="Android 9 o superior" src="https://img.shields.io/badge/Android-9%2B-3DDC84?style=flat-square">
    <img alt="Arquitectura ARM64" src="https://img.shields.io/badge/ABI-arm64--v8a-464656?style=flat-square">
    <img alt="Versión 10.5.3" src="https://img.shields.io/badge/versión-10.5.3-9B5DE5?style=flat-square">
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

## Aeri Android 10.5.3

### Novedades

- **Teclado del buscador principal.** La barra usa el editor de Android para escribir, corregir, seleccionar y borrar texto. Al pulsar **Buscar**, Aeri recibe la consulta completa, incluida la última palabra que acaba de confirmar el teclado.
- **Cambio de buscador.** Al limpiar la barra o pasar al filtro de una playlist, Aeri descarta las pulsaciones pendientes del campo anterior. El dictado y el reconocimiento de canciones conservan sus controles.

### Cambios de la versión 10.5.2

- **Inicio y Explorar.** Al deslizar una fila de canciones, Aeri prepara las columnas visibles y las que están a punto de entrar en pantalla. Mantiene el espacio de las demás para que el desplazamiento sea continuo.
- **Playlists largas.** Aeri reutiliza los cálculos de duración y los resultados de búsqueda mientras la lista y los filtros sigan iguales. Si editas la lista o llegan más canciones, actualiza esos datos.
- **Reproductor.** La barra evita copiar de nuevo los datos de la pista en cada fotograma. También se reduce el trabajo al mostrar los nombres de los artistas.

### Cambios de la versión 10.5.1

- **Búsqueda.** Al enviar otra consulta, Aeri cancela el trabajo pendiente de la anterior. Las sugerencias se gestionan por separado.
- **Redes con mucha actividad.** El catálogo limita las peticiones simultáneas por dispositivo. Si el servicio indica que está saturado, Aeri espacia los reintentos. El audio y el inicio de sesión quedan fuera de estas colas.
- **Carátulas.** Al desplazarte rápido, Aeri limita las miniaturas en espera, reserva espacio para las portadas locales y elimina los errores antiguos de la caché.
- **Actualizaciones por Wi-Fi.** Si ya tienes la versión actual, la comprobación automática puede terminar con una sola consulta de cabeceras a GitHub. Al actualizar, Aeri sigue comprobando el tamaño, la suma SHA-256, el paquete y la firma.

### Cambios de la versión 10.5.0

<p>
  <img src="site/badge/note_white.png" alt="Corcheas rojas sobre blanco" width="80">
  <img src="site/badge/note_black.png" alt="Corcheas rojas sobre negro" width="80">
  <img src="site/badge/white_on_red.png" alt="Corcheas blancas sobre rojo" width="80">
  <img src="site/badge/black_on_red.png" alt="Corcheas negras sobre rojo" width="80">
</p>

- **Búsqueda de canciones.** Las coincidencias exactas de título y artista suben en la lista. Prueba a escribir «Corazón Maluma» o «maluma corazon». Aeri también reconoce palabras incompletas y algunos errores de una letra en los resultados que devuelve YouTube Music.
- **Más resultados visibles.** Aeri reconoce canciones que llegan como tarjetas y muestra la sugerencia de ortografía incluso si no hay resultados. Al cargar más canciones se conserva el orden de las filas que ya ves.
- **Iconos.** Las notas ahora son dos corcheas unidas. En **Ajustes → Icono de la app** puedes elegir **Rojo sobre blanco**, **Rojo sobre negro**, **Blanco sobre rojo** o **Negro sobre rojo**. Si ya tenías uno de los dos primeros, se conserva tu combinación de colores.

### Cambios de la versión 10.4.0

- **Inicio y carátulas.** La caché mantiene el recuento de memoria y de imágenes pendientes. Al desplazarte, Aeri reutiliza memoria para buscar las miniaturas y descarta respuestas que ya no corresponden a la imagen solicitada.
- **Playlists.** La búsqueda y la selección comparten el orden de las filas. Al seleccionar varias canciones, Aeri solo copia sus datos cuando una acción los necesita.
- **Música sin conexión.** Aeri usa el índice de descargas para encontrar la portada de un vídeo cuya versión de audio está guardada. Se conservan las rutas de las carátulas anteriores.

### Cambios de la versión 10.3.1

- Aeri termina de escribir y cerrar el APK antes de indicar que la descarga terminó. Después muestra la verificación como una etapa separada.
- Si Android omite el certificado en la primera consulta, Aeri utiliza otra consulta del sistema. Una firma diferente sigue bloqueando la instalación.
- El APK completo se conserva fuera de la caché temporal. Si falla la lectura del certificado, se puede reintentar sin volver a descargarlo. Aeri vuelve a comprobar su tamaño y SHA-256.
- Los mensajes distinguen los problemas de almacenamiento, archivo dañado, lectura del certificado, firma y compatibilidad.

Si una versión anterior falla al llegar al 100 %, descarga el APK [desde GitHub](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/Aeri-Android-arm64.apk) por Wi-Fi y pulsa **Actualizar** en Android. Conserva la instalación existente para mantener tus datos. La corrección se aplica a las siguientes actualizaciones desde Aeri.

### Cambios de la versión 10.3.0

- **Tema del dispositivo.** Elige **Ajustes → Temas → Modo → Sistema**. Aeri lee el modo claro u oscuro al iniciarse, al volver a la aplicación y cuando Android cambia de tema. Las opciones **Claro** y **Oscuro** siguen disponibles.
- **Cambio de icono.** El acceso de la pantalla de inicio se gestiona por separado del reproductor. Al abrir Aeri se comprueba qué icono está activo en Android.
- **Colores sin conexión.** Las canciones descargadas usan la misma carátula local para calcular el fondo y el acento con y sin conexión. Si falta la portada de una descarga anterior, Aeri intenta recuperarla del archivo de audio o de las miniaturas guardadas.
- **Cuatro iconos nuevos.** Aurora, Orbit, Pulse y Prisma se suman a las diez opciones anteriores en **Ajustes → Icono de la app**.

### Playlists sin conexión

Abre la misma playlist de siempre en **Biblioteca → Listas de reproducción**. También puedes usar su tarjeta si ya aparece en Inicio o en la barra lateral. Pulsa **Reproducir**, elige una canción o usa el modo aleatorio. Cuando toda la lista está descargada, Aeri reconoce los archivos automáticamente, incluso si abres la app en modo avión. **Descargas** sigue disponible para gestionar los archivos.

- Si Aeri 10.0.0 ya guardó la playlist, actualiza sin desinstalar. Se reutilizan los archivos y el orden guardado, incluidas las canciones repetidas.
- Si descargaste las pistas por separado y Aeri aún no conoce el orden de la lista, ábrela una vez con internet y deja que cargue completa. Conserva el acceso a la carpeta local y usa la misma cuenta y canal.
- El buscador de la playlist, la cola y las letras guardadas funcionan sin conexión. Si falta alguna letra, abre la lista con Wi-Fi y el ahorro de datos desactivado para que Aeri intente recuperarla. Los vídeos en línea y la sincronización de cambios requieren internet.

### Rendimiento en teléfonos y tablets

- La app consulta el índice de descargas para encontrar el audio local de un vídeo. Evita preparar una segunda copia de la próxima descarga en memoria desde el inicio de la canción actual. Se conserva la preparación de las transiciones entre pistas.
- El mantenimiento de carátulas se ejecuta fuera del hilo de la interfaz. Se reducen las escrituras repetidas al reutilizar imágenes.
- Sin red, Aeri consulta las letras locales. Con datos móviles reutiliza las letras guardadas y deja la recuperación automática de letras pendientes para Wi-Fi.

### Funciones de la versión 8

- **Bluetooth** — Aeri consulta la frecuencia de salida multimedia que comunica Android. Desde Android 13 también puede usar las frecuencias declaradas por la salida Bluetooth activa. Android sigue eligiendo el códec. Si la ruta no admite el formato solicitado, Aeri recurre a la configuración compatible del dispositivo.
- **Continuidad** — La salida predeterminada permite que Android ajuste el búfer si los datos llegan tarde. La reserva de audio pasa de 80 a 120 ms. Aeri atenúa los picos que saturarían la señal y suaviza la transición al silencio y el regreso del audio si se agota la reserva.
- **Actualizaciones** — En **Ajustes → Acerca de → Actualizaciones** puedes abrir la última publicación en GitHub. El aviso de nueva versión también enlaza a la publicación detectada. La descarga muestra el porcentaje y puede continuar desde el último tramo guardado si se interrumpe el Wi-Fi y el servidor acepta la reanudación.

### Funciones de la versión 7

- **Batería** — Cuando la aplicación deja de tener una superficie visible, Aeri detiene el vídeo, la portada animada y el visualizador. El audio sigue en segundo plano y el vídeo continúa en el minirreproductor visible. Al pausar, la salida local se libera tras cinco segundos de inactividad.
- **Interfaz** — Si solo cambian el tiempo y la barra de progreso, Aeri ajusta la frecuencia de dibujo al ancho de la pantalla, la duración y la velocidad de reproducción. Los gestos y las animaciones pueden pedir un fotograma en cualquier momento.
- **Datos móviles** — Durante la reproducción, Aeri carga el audio por tramos cerca de la posición actual. Así puede evitar transferir partes que saltas. Se mantienen la calidad elegida, la reproducción con Wi-Fi, las descargas completas y el ajuste de ahorro de datos.

### Funciones de la versión 6

- **Canciones y playlists** — Abre el menú de una canción y pulsa **Descargar**. En una playlist, toca la flecha de descarga para guardar la lista completa. Aeri solicita la mejor calidad original disponible para tu cuenta y la fuente. Consulta el progreso y las canciones guardadas en **Biblioteca → Descargas**.
- **Carpeta de destino** — En la primera descarga elige una carpeta en el selector de Android y pulsa **Usar esta carpeta**. Puedes cambiarla en **Ajustes → Descargas → Cambiar**. Las canciones ya guardadas conservan su ubicación. Con datos móviles, Aeri pide confirmación antes de descargar.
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

- Con el buscador vacío, el **micrófono** abre el dictado del sistema. El servicio de voz instalado puede procesar el audio en línea. Los **auriculares** conservan el reconocimiento de canciones del entorno. Con texto escrito, pulsa la lupa o Buscar en el teclado.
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

Si ya tienes Aeri con la misma firma, instala la versión 10.5.3 encima con Wi-Fi y pulsa **Actualizar**. Se conserva la identidad del paquete. Desinstalar Aeri puede eliminar tu sesión y tus descargas privadas.

### Última versión pública

Se necesita **Android 9 o posterior**, un dispositivo **ARM64** con soporte para aplicaciones de 64 bits y **OpenGL ES 3.0**. El paquete es `app.aerimusic.android` y la API objetivo es 35. La versión visible es **10.5.3** y su código interno es 29.

1. Pulsa **[Descargar APK para Android](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/Aeri-Android-arm64.apk)** desde el teléfono o la tablet. También puedes elegir la versión inicial en [Releases](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases) y abrir **Assets**.
2. Abre `Aeri-Android-arm64.apk` en Descargas. Si Android solicita permiso para instalar desde el navegador o el gestor de archivos, concédelo solo si confías en el origen.
3. Pulsa **Instalar** o **Actualizar**. Una compilación propia con otra firma no se puede actualizar directamente con estos APK.

Cada versión incluye un archivo `SHA256SUMS.txt` para verificar la descarga. Los archivos **Source code** en ZIP y TAR contienen el código para compilar. Desinstalar Aeri puede borrar tus datos y descargas.

### Actualizaciones por Wi-Fi

Desde la versión 3, Aeri programa una consulta a GitHub cada seis horas. Android puede retrasarla. La tarea automática requiere Wi-Fi validada por Android. La comprobación manual también admite Wi-Fi con acceso a GitHub cuando el sistema no puede validar la red. Si la red cambia, Aeri interrumpe la transferencia. Comprueba el SHA-256, la versión, la compatibilidad y la firma. En Android 12 o posterior intenta completar la instalación automáticamente si tiene permiso y el sistema lo admite. En los demás casos aparece un aviso para que confirmes la instalación.

Para comprobarla ahora, abre **Ajustes → Acerca de → Actualizaciones → Comprobar ahora**. Android puede pedirte el permiso **Instalar aplicaciones desconocidas** para Aeri. Solo concédelo si confías en el origen. Puedes retirarlo en los ajustes del sistema. Si deniegas las notificaciones, Aeri podrá avisarte dentro de la aplicación.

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

Para esta entrega se ejecutan [pruebas de Rust](docs/VALIDACION.md) y comprobaciones Java de red, actualizaciones, carpetas, teclado, márgenes, carátulas, sesión y cambio de icono. En una simulación de Inicio con 80 secciones, al desplazarse a la mitad se recalcularon 4 tras la medición inicial. La altura de la página se mantuvo. Este dato mide trabajo de distribución en la simulación. La tasa de fotogramas y el consumo de batería se miden en el teléfono.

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
