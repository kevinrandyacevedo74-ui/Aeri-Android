# Aeri para Android · Versión 10.5.3

Adaptación experimental de [Aeri 0.5.0](https://github.com/grapedjuice/ytm-rs/tree/9029758d54691e3540fad7bff7286d135a4a01bb) bajo [GPL-3.0-only](../LICENSE). Esta compilación de prueba requiere Android 9 o posterior, ARM64 y OpenGL ES 3.0. Tiene como objetivo la API 35 y usa el identificador `app.aerimusic.android`. La paridad funcional y visual sigue pendiente de pruebas sobre Android.

## Novedades

- **Teclado del buscador principal.** La barra usa el editor de Android para escribir, corregir, seleccionar y borrar texto. Al pulsar **Buscar**, Aeri recibe la consulta completa, incluida la última palabra que acaba de confirmar el teclado.
- **Cambio de buscador.** Al limpiar la barra o pasar al filtro de una playlist, Aeri descarta las pulsaciones pendientes del campo anterior. El dictado y el reconocimiento de canciones conservan sus controles.

## Cambios de la versión 10.5.2

- **Inicio y Explorar.** Al deslizar una fila de canciones, Aeri prepara las columnas visibles y las que están a punto de entrar en pantalla. Mantiene el espacio de las demás para que el desplazamiento sea continuo.
- **Playlists largas.** Aeri reutiliza los cálculos de duración y los resultados de búsqueda mientras la lista y los filtros sigan iguales. Si editas la lista o llegan más canciones, actualiza esos datos.
- **Reproductor.** La barra evita copiar de nuevo los datos de la pista en cada fotograma. También se reduce el trabajo al mostrar los nombres de los artistas.

## Cambios de la versión 10.5.1

- **Búsqueda.** Al enviar otra consulta, Aeri cancela el trabajo pendiente de la anterior. Las sugerencias se gestionan por separado.
- **Redes con mucha actividad.** El catálogo limita las peticiones simultáneas por dispositivo. Si el servicio indica que está saturado, Aeri espacia los reintentos. El audio y el inicio de sesión quedan fuera de estas colas.
- **Carátulas.** Al desplazarte rápido, Aeri limita las miniaturas en espera, reserva espacio para las portadas locales y elimina los errores antiguos de la caché.
- **Actualizaciones por Wi-Fi.** Si ya tienes la versión actual, la comprobación automática puede terminar con una sola consulta de cabeceras a GitHub. Al actualizar, Aeri sigue comprobando el tamaño, la suma SHA-256, el paquete y la firma.

## Cambios de la versión 10.5.0

- **Búsqueda de canciones.** Las coincidencias exactas de título y artista suben en la lista. Prueba a escribir «Corazón Maluma» o «maluma corazon». Aeri también reconoce palabras incompletas y algunos errores de una letra en los resultados que devuelve YouTube Music.
- **Más resultados visibles.** Aeri reconoce canciones que llegan como tarjetas y muestra la sugerencia de ortografía incluso si no hay resultados. Al cargar más canciones se conserva el orden de las filas que ya ves.
- **Iconos.** Las notas ahora son dos corcheas unidas. En **Ajustes → Icono de la app** puedes elegir **Rojo sobre blanco**, **Rojo sobre negro**, **Blanco sobre rojo** o **Negro sobre rojo**. Si ya tenías uno de los dos primeros, se conserva tu combinación de colores.

## Cambios de la versión 10.4.0

- **Inicio y carátulas.** La caché mantiene el recuento de memoria y de imágenes pendientes. Al desplazarte, Aeri reutiliza memoria para buscar las miniaturas y descarta respuestas que ya no corresponden a la imagen solicitada.
- **Playlists.** La búsqueda y la selección comparten el orden de las filas. Al seleccionar varias canciones, Aeri solo copia sus datos cuando una acción los necesita.
- **Música sin conexión.** Aeri usa el índice de descargas para encontrar la portada de un vídeo cuya versión de audio está guardada. Se conservan las rutas de las carátulas anteriores.

## Cambios de la versión 10.3.1

- Aeri termina de escribir y cerrar el APK antes de indicar que la descarga terminó. Después muestra la verificación como una etapa separada.
- Si Android omite el certificado en la primera consulta, Aeri utiliza otra consulta del sistema. Una firma diferente sigue bloqueando la instalación.
- El APK completo se conserva fuera de la caché temporal. Si falla la lectura del certificado, se puede reintentar sin volver a descargarlo. Aeri vuelve a comprobar su tamaño y SHA-256.
- Los mensajes distinguen los problemas de almacenamiento, archivo dañado, lectura del certificado, firma y compatibilidad.

Si una versión anterior falla al llegar al 100 %, descarga el APK [desde GitHub](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/latest/download/Aeri-Android-arm64.apk) por Wi-Fi y pulsa **Actualizar** en Android. Conserva la instalación existente para mantener tus datos. La corrección se aplica a las siguientes actualizaciones desde Aeri.

## Cambios de la versión 10.3.0

- **Tema del dispositivo.** Elige **Ajustes → Temas → Modo → Sistema**. Aeri lee el modo claro u oscuro al iniciarse, al volver a la aplicación y cuando Android cambia de tema. Las opciones **Claro** y **Oscuro** siguen disponibles.
- **Cambio de icono.** El acceso de la pantalla de inicio se gestiona por separado del reproductor. Al abrir Aeri se comprueba qué icono está activo en Android.
- **Colores sin conexión.** Las canciones descargadas usan la misma carátula local para calcular el fondo y el acento con y sin conexión. Si falta la portada de una descarga anterior, Aeri intenta recuperarla del archivo de audio o de las miniaturas guardadas.
- **Cuatro iconos nuevos.** Aurora, Orbit, Pulse y Prisma se suman a las diez opciones anteriores en **Ajustes → Icono de la app**.

## Playlists sin conexión

Abre la misma playlist de siempre en **Biblioteca → Listas de reproducción**. También puedes usar su tarjeta si ya aparece en Inicio o en la barra lateral. Pulsa **Reproducir**, elige una canción o usa el modo aleatorio. Cuando toda la lista está descargada, Aeri reconoce los archivos automáticamente, incluso si abres la app en modo avión. **Descargas** sigue disponible para gestionar los archivos.

- Si Aeri 10.0.0 ya guardó la playlist, actualiza sin desinstalar. Se reutilizan los archivos y el orden guardado, incluidas las canciones repetidas.
- Si descargaste las pistas por separado y Aeri aún no conoce el orden de la lista, ábrela una vez con internet y deja que cargue completa. Conserva el acceso a la carpeta local y usa la misma cuenta y canal.
- El buscador de la playlist, la cola y las letras guardadas funcionan sin conexión. Si falta alguna letra, abre la lista con Wi-Fi y el ahorro de datos desactivado para que Aeri intente recuperarla. Los vídeos en línea y la sincronización de cambios requieren internet.

## Versión 8 · Audio y actualizaciones

- **Bluetooth** — Aeri consulta la frecuencia de salida multimedia que comunica Android. Desde Android 13 también puede usar las frecuencias declaradas por la salida Bluetooth activa. Android sigue eligiendo el códec. Si la ruta no admite el formato solicitado, Aeri recurre a la configuración compatible del dispositivo.
- **Continuidad** — La salida predeterminada permite que Android ajuste el búfer si los datos llegan tarde. La reserva de audio pasa de 80 a 120 ms. Aeri atenúa los picos que saturarían la señal y suaviza la transición al silencio y el regreso del audio si se agota la reserva.
- **Actualizaciones** — En **Ajustes → Acerca de → Actualizaciones** puedes abrir la última publicación en GitHub. El aviso de nueva versión también enlaza a la publicación detectada. La descarga muestra el porcentaje y puede continuar desde el último tramo guardado si se interrumpe el Wi-Fi y el servidor acepta la reanudación.

## Versión 7 · Batería y datos móviles

- **Batería** — Cuando la aplicación deja de tener una superficie visible, Aeri detiene el vídeo, la portada animada y el visualizador. El audio sigue en segundo plano y el vídeo continúa en el minirreproductor visible. Al pausar, la salida local se libera tras cinco segundos de inactividad.
- **Interfaz** — Si solo cambian el tiempo y la barra de progreso, Aeri ajusta la frecuencia de dibujo al ancho de la pantalla, la duración y la velocidad de reproducción. Los gestos y las animaciones pueden pedir un fotograma en cualquier momento.
- **Datos móviles** — Durante la reproducción, Aeri carga el audio por tramos cerca de la posición actual. Así puede evitar transferir partes que saltas. Se mantienen la calidad elegida, la reproducción con Wi-Fi, las descargas completas y el ajuste de ahorro de datos.

## Búsqueda dentro de una playlist

El editor se identifica por playlist y conserva su conexión con el teclado durante el ajuste del área visible. Al buscar, Aeri reserva margen bajo el campo dentro de la lista cuando es posible. Un EditText nativo gestiona la composición, la selección y el menú del portapapeles. El puente entrega la consulta completa al filtro de egui.

## Uso de la aplicación

- En **Ajustes → Cuenta**, elige Spotify o YouTube Music. Al validar la cuenta nueva se cierra la otra. Al migrar dos sesiones previas se conserva YouTube Music. **Conexiones** admite importar enlaces públicos de Spotify con YouTube Music conectado. Las listas privadas que requieren ambas cuentas a la vez dejan de estar disponibles para la transferencia.
- En las playlists, la lupa abre el teclado incluso en listas cortas. El icono de copiar guarda el texto completo.
- Descarga una canción desde su menú o una playlist completa con su botón de descarga. Android solicita acceso a la carpeta elegida. Puedes cambiar el destino en **Ajustes → Descargas** y ver las canciones en **Biblioteca → Descargas**.
- Inicio muestra el estado del ahorro de datos. Está desactivado de forma predeterminada en instalaciones nuevas y se respeta la preferencia anterior al actualizar.
- En **Ajustes → General → Red**, el ahorro de datos mantiene audio, letras y portadas estáticas tanto con Wi-Fi como con datos móviles. Desactívalo para recuperar los controles de vídeo.
- Con el buscador vacío, el **micrófono** abre el dictado del sistema. El servicio de voz instalado puede procesar el audio en línea. Los **auriculares** conservan el reconocimiento de canciones del entorno. Con texto escrito, pulsa la lupa o Buscar en el teclado.
- Inicio y la pantalla bloqueada permiten seguir escuchando. Al retirar Aeri de Recientes, el servicio de reproducción detiene la sesión cuando Android le entrega el evento de cierre.
- **Ajustes → Acerca de → Actualizaciones** permite consultar GitHub. Desde la versión 3, Aeri programa una consulta a GitHub cada seis horas. Android puede retrasarla. La tarea automática requiere Wi-Fi validada por Android. La comprobación manual también admite Wi-Fi con acceso a GitHub cuando el sistema no puede validar la red. Si la red cambia, Aeri interrumpe la transferencia. Comprueba el SHA-256, la versión, la compatibilidad y la firma. En Android 12 o posterior intenta completar la instalación automáticamente si tiene permiso y el sistema lo admite. En los demás casos aparece un aviso para que confirmes la instalación.

## Numeración

| Versión visible | Nombre del manifiesto | Código interno |
| --- | --- | --- |
| 1.0.0 | `1.0.0-android.9` | 9 |
| 2.0.0 | `2.0.0-android.10` | 10 |
| 3.0.0 | `3.0.0-android.11` | 11 |
| 4.0.0 | `4.0.0-android.12` | 12 |
| 5.0.0 | `5.0.0-android.13` | 13 |
| 6.0.0 | `6.0.0-android.14` | 14 |
| 7.0.0 | `7.0.0-android.15` | 15 |
| 8.0.0 | `8.0.0-android.16` | 16 |
| 9.0.0 | `9.0.0-android.17` | 17 |
| 9.0.1 | `9.0.1-android.18` | 18 |
| 9.0.2 | `9.0.2-android.19` | 19 |
| 10.0.0 | `10.0.0-android.20` | 20 |
| 10.1.0 | `10.1.0-android.21` | 21 |
| 10.2.0 | `10.2.0-android.22` | 22 |
| 10.3.0 | `10.3.0-android.23` | 23 |
| 10.3.1 | `10.3.1-android.24` | 24 |
| 10.4.0 | `10.4.0-android.25` | 25 |
| 10.5.0 | `10.5.0-android.26` | 26 |
| 10.5.1 | `10.5.1-android.27` | 27 |
| 10.5.2 | `10.5.2-android.28` | 28 |
| 10.5.3 | `10.5.3-android.29` | 29 |

La etiqueta de publicación debe coincidir con el nombre del manifiesto precedido de `v`. Su sufijo numérico debe coincidir con el código del APK para que el actualizador pueda verificarlo. Conserva la firma y aumenta el código en cada actualización.

## Arquitectura y alcance

El original dibuja la interfaz en Rust con egui y eframe, reproduce audio con rodio y CPAL, almacena el historial en SQLite y utiliza su propio cliente de YouTube Music. El código de arranque compartido está en [src/app.rs](../src/app.rs). El ejecutable de escritorio lo incluye desde [main.rs](../src/main.rs). En Android [lib.rs](../src/lib.rs) lo compila como biblioteca nativa y [android_main](../src/android/mod.rs) recibe la actividad de Android. El catálogo y la reproducción siguen usando el backend original. Se mantienen los temas, recursos gráficos, tipografías, traducciones, animaciones y controles de Aeri.

La ventana mínima de escritorio de 760 × 480 puntos deja de aplicarse en Android. La distribución se calcula con el espacio de la ventana en puntos lógicos tras aplicar la densidad y el zoom. Al cambiar la orientación también se recalcula la distribución.

| Espacio disponible | Comportamiento previsto |
| --- | --- |
| Menos de 720 puntos de ancho o 560 de alto | El botón de la barra superior abre la navegación original en un panel superpuesto desplazable. Incluye atrás, adelante y actualizar. |
| Ventana de al menos 720 × 560 | Se conserva la barra lateral de escritorio y su opción de contraerla. |
| Barra de menos de 472 puntos útiles o 510 con velocidad activada | Con una pista cargada, canción, controles de reproducción y herramientas ocupan tres filas. |
| Desde ese umbral hasta menos de 760 puntos útiles | Los controles y herramientas comparten una fila bajo la información de la pista, si la hay. |
| Desde 760 puntos útiles | Se utiliza la fila de escritorio con sus reglas de ajuste. |

La cola limita su ancho a la ventana. Las cabeceras de colecciones, las pestañas de búsqueda, las letras y los ajustes se reorganizan cuando no caben. En el control compacto de volumen, un toque abre el deslizador y una pulsación prolongada silencia. Atrás sigue la navegación de Aeri y puede mandar la actividad al fondo al llegar al inicio.

## Integraciones y límites conocidos

| Área | Estado de esta compilación |
| --- | --- |
| YouTube Music | Conserva las rutas de red originales, entre ellas InnerTube, WebMusic y QuickJS. Faltan pruebas con el servicio en vivo. Android restringe la ejecución de binarios descargados y los auxiliares de escritorio de yt-dlp son incompatibles. El intento de usar ese respaldo devuelve un error. Los contenidos, vídeos y descargas que dependan de él pueden fallar. |
| Cuentas | Android no ofrece el proceso de inicio de sesión de escritorio. La actividad abre las páginas originales de Google y Spotify en WebView y devuelve la sesión al cliente de Aeri. Google puede rechazar el acceso desde una vista integrada. Las credenciales que guarda Aeri se cifran con una clave de Android Keystore. El WebView mantiene su propio almacén de cookies compartido y la limpieza afecta a ambos sitios. |
| Audio | Se incluye un servicio multimedia en primer plano, MediaSession, foco de audio y controles en la notificación. La cola comparte el bucle nativo con la ventana y puede avanzar sin fotogramas. Falta comprobar las transiciones y los controles en dispositivos reales. El servicio termina al destruir la actividad o quitar la tarea. |
| Archivos | El selector de documentos usa copias temporales privadas para los lectores y escritores originales. Se conservan las canciones previamente guardadas en el almacenamiento privado. Desinstalar puede eliminar esos archivos. |
| Ventanas | Android administra la pantalla completa y la imagen en imagen, si el sistema la permite. Las posiciones flotantes libres, la bandeja de sistema, el inicio al abrir sesión, los atajos globales y el reinicio automático del ejecutable carecen de la integración de escritorio. Los ajustes que requieran reiniciar pueden precisar cerrar y abrir el proceso manualmente. |
| Otras funciones | El proceso de Sing y sus bibliotecas ONNX de escritorio, la captura del audio del sistema para reconocimiento y Discord IPC carecen de adaptación Android. AccessKit de escritorio tampoco está incluido en esta actividad. Algunos ajustes heredados pueden seguir visibles aunque la plataforma no permita su efecto. |

## Compilar y verificar

Desde la raíz del repositorio en Linux x86-64 se necesita Rust estable con el destino ARM64, JDK 17 o 21, herramientas de compilación C/C++, Perl, Python 3.9+, zip y libclang para generar los enlaces de QuickJS. Instalar con el SDK de Android la plataforma 35, Build Tools 35.0.0 y NDK r27d. Ajustar las rutas al SDK y a libclang locales.

```bash
rustup target add aarch64-linux-android
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.3.13750724"
export LIBCLANG_PATH=/usr/lib/llvm-19/lib
./android/build.sh
python3 android/verify.py
```

Se probó la compilación con Rust 1.100.1 y Java 21 con ECJ. Por defecto el script usa javac. Se puede indicar la ruta de Eclipse Compiler con `ECJ_JAR`. Las variables `ANDROID_JAR` y `BUILD_TOOLS` admiten otras rutas. La compilación usa el perfil Cargo `apk`, las versiones de Cargo.lock y las variantes originales del icono extraídas por `launcher_icons.py` con Python 3.9 o superior. Genera `target/android/Aeri-arm64-debug.apk` con firma local de pruebas. La clave está en `target/android/debug.keystore` y se excluye del código entregado. Una compilación generada con otra clave no puede instalarse encima de esta como actualización.

El verificador examina la firma, la alineación, el manifiesto, las clases DEX, los puntos de entrada nativos, los segmentos ELF de 16 KiB y los nombres de símbolos requeridos frente a las bibliotecas del NDK para API 28. También ejecuta pruebas de geometría del reproductor para 793 anchos enteros y tres alturas, con y sin velocidad, y de navegación para ventanas de teléfono y tablet. Valida la conversión de planos YUV, la cola de vídeo, 17 escenarios de márgenes simulados y la asociación de carátulas al cambiar de canción. Para validar una actualización, se pueden pasar las rutas de ambos APK a `python3 android/verify.py nuevo.apk anterior.apk`. El segundo argumento activa la comprobación del paquete, las versiones y el certificado de ambas entregas.

Las pruebas de [distribución](tests/layout/layout.rs) usan egui sin GPU con las funciones de diseño de la aplicación. Incluyen paneles de prueba en una ventana de 720 × 1600 píxeles con escala 1,83 y márgenes simulados, otras densidades, rotación, controles con y sin pista, teclado y un gesto de desplazamiento. La escala y los márgenes reales dependen del equipo y del zoom. Estas pruebas no ejecutan el APK ni reproducen contenido de YouTube Music.

El verificador también ejecuta las pruebas originales del modelo, la cola y el orden aleatorio con tipos auxiliares mínimos para la interfaz y Jam. Simula eventos sucesivos de reproducción en el bucle nativo sin fotogramas y comprueba el estado del servicio al cambiar de pista durante el arranque, adelantar en pausa y reanudar. En una página de prueba de 80 secciones, tras la medición inicial, se recalcularon 4 a mitad del recorrido manteniendo una altura de 21 236 puntos. Este resultado mide llamadas de distribución en una prueba de egui. Los tiempos de fotograma y el consumo de batería requieren un dispositivo real.

## Comprobación del teclado

Con la versión 10.5.3, prueba el buscador principal con el teclado del fabricante y con Gboard. Toca la barra, escribe «Más música», acepta una corrección, borra una letra, pega otra palabra y pulsa **Buscar** sin esperar. Comprueba que ves la frase completa en los resultados. Repite con la lupa, con la pantalla girada y tras volver de una playlist. Borra la consulta y prueba el dictado y el reconocimiento de canciones.

1. Prueba con listas de 3 y de 30 canciones y coloca su buscador cerca del borde inferior.
2. En vertical y horizontal, toca el filtro con un teclado alto y con uno compacto. Comprueba que mantiene el foco, que la consulta sigue visible y que los resultados se filtran al escribir.
3. Mantén pulsada la consulta, pégala de nuevo y comprueba los acentos. Prueba también las acciones del portapapeles desde el teclado si este las ofrece.
4. Cierra el teclado, desplázate por los resultados y abre otra playlist. Comprueba que la consulta y el foco no pasan a la siguiente lista.

## Validación pendiente en dispositivo

Con un dispositivo de pruebas ARM64 autorizado por ADB se puede iniciar la compilación local con los siguientes comandos.

```bash
adb install -r target/android/Aeri-arm64-debug.apk
adb shell am start -W -n app.aerimusic.android/.AeriActivity
```

1. Comprobar el arranque en frío, el acceso sin cuenta y la carga de la página de inicio. Repetir en teléfono compacto, teléfono grande y tablet. Incluir Android 9 y 15 o posterior.
2. Alternar navegación con botones y gestos desde los ajustes del sistema. Verificar la cámara frontal, la isla, los bordes laterales, la barra de tareas y el teclado en horizontal. Comparar con escritorio usando el mismo tema y los mismos contenidos. Girar con la búsqueda, el teclado, un menú, la cola y los ajustes abiertos. Probar pantalla dividida, títulos largos, zoom y navegación gestual. Comprobar que cada control sigue visible o accesible y que la rotación conserva el estado.
3. Probar inicio, cancelación, persistencia y cierre de sesión con cuentas de prueba. Registrar los rechazos del proveedor sin registrar datos de sesión. Verificar biblioteca, listas y favoritos.
4. Saltar rápidamente entre canciones con carátulas diferentes y comprobar en la notificación, la pantalla de bloqueo y la isla del fabricante que ninguna carátula anterior persiste. Repetir sin conexión con pistas descargadas. Reproducir varias pistas seguidas, buscar dentro de una canción, cambiar la velocidad, abrir letras y vídeo. Bloquear la pantalla, usar auriculares y la notificación, interrumpir con otra fuente de audio y volver desde imagen en imagen.
5. Verificar las descargas individuales y de playlists, el acceso a la carpeta tras reiniciar, la reproducción de archivos guardados, importación de letras, temas y exportaciones. Comprobar cancelación del selector y falta de espacio.
6. Comparar esta compilación y la anterior en el mismo equipo y con la misma conexión. Medir el tiempo hasta la primera imagen y las pausas a 360p, 480p, 720p y 1080p. Probar búsquedas al inicio y al final del vídeo y cambios de calidad. Medir arranque, tiempos de fotograma, batería, memoria y cortes de audio durante desplazamiento, rotación y reproducción prolongada. Comparar cada incidencia con la misma versión de escritorio.

En el entorno de compilación no había dispositivo Android ni emulador operativo. Tampoco se ejecutó la suite completa de escritorio, que requiere dependencias de desarrollo de ALSA, GTK y WebKitGTK en Linux.
