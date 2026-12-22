# Aeri para Android · Actualización 9 en prueba

Adaptación experimental de [Aeri 0.5.0](https://github.com/grapedjuice/ytm-rs/tree/9029758d54691e3540fad7bff7286d135a4a01bb) bajo [GPL-3.0-only](../LICENSE). Esta compilación de prueba requiere Android 9 o posterior, ARM64 y OpenGL ES 3.0. Tiene como objetivo la API 35 y usa el identificador `app.aerimusic.android`. La paridad funcional y visual sigue pendiente de pruebas sobre Android.

## Cambios en 0.5.0-android.9

- En **Ajustes → Descargas → Carpeta de descargas → Cambiar**, elige la memoria interna o una unidad que Android permita usar. Escribe una ruta como `Favoritas/2026`. Los archivos anteriores se quedan donde estaban. Las carpetas pertenecen a Aeri y Android puede borrarlas si desinstalas la aplicación.
- En **Descargas**, elige **Mejor original** para guardar AAC u Opus de la mayor calidad compatible que ofrezca la fuente. Es el ajuste inicial de una instalación nueva. Al actualizar se conserva el formato anterior. Elegir MP3 explícitamente permite mantener la conversión.
- Con datos móviles se pide permiso para cada descarga o lote. Si cambia la conexión a datos durante una descarga sin autorización, vuelve a iniciarla para confirmarla. Por Wi-Fi se mantiene únicamente el aviso habitual de listas muy grandes.
- En **Ajustes → Reproducción**, el ahorro de datos móviles mantiene audio, letras y portadas estáticas. Al volver al Wi-Fi, reaparecen los controles de vídeo según la configuración anterior.
- Con el buscador vacío, el **micrófono** abre el dictado del sistema. El servicio de voz instalado puede procesar el audio en línea. Los **auriculares** conservan el reconocimiento de canciones del entorno. Con texto escrito, pulsa la lupa o Buscar en el teclado.
- Inicio y la pantalla bloqueada permiten seguir escuchando. Al retirar Aeri de Recientes, el servicio de reproducción detiene la sesión cuando Android le entrega el evento de cierre.
- **Ajustes → Acerca de → Actualizaciones** permite consultar GitHub. Android programa una consulta cada siete días con Wi-Fi e Internet. Aeri avisa de las versiones posteriores y solicita confirmación antes de descargar e instalar.

## Cambios en 0.5.0-android.8

- El editor de búsqueda conserva su identificador al cambiar la distribución. El teclado de Android maneja la composición, la acción Buscar y las teclas de edición. Desde la API 30, Aeri usa los márgenes del teclado para evitar un segundo ajuste de la ventana.
- Las páginas solicitan fotogramas durante el desplazamiento por inercia. Las filas horizontales conservan las dimensiones y los identificadores de las tarjetas que quedan fuera de pantalla sin dibujarlas.
- El vídeo tiene controles táctiles en la vista normal y en pantalla completa. Durante la reproducción se ocultan tras tres segundos de inactividad. Al pausar o arrastrar la barra de progreso se mantienen visibles.
- La ventana PiP usa la proporción del vídeo y actualiza el contenido al redimensionarse. Desde la API 31 se habilita el redimensionamiento continuo. El sistema controla los gestos y los límites de tamaño.

## Cambios en 0.5.0-android.7

Abre el APK y pulsa **Actualizar** sobre la versión 5 o la prueba 6.

- El margen superior usa el máximo del recorte de pantalla y la barra de estado. El fondo de reproducción continúa bajo el reloj con una capa de contraste.
- Desde la API 29, [Edges](java/app/aerimusic/android/Edges.java) consulta las zonas de interacción del sistema junto con las de navegación y gestos. [SafeArea](java/app/aerimusic/android/SafeArea.java) limita la reserva del indicador de gestos a 16 dp. Los botones, las barras de tareas interactivas, el teclado y los recortes conservan su área completa. En la API 28 se respeta la barra del sistema.
- El fondo bajo la navegación usa el color de la barra de reproducción, incluso cuando el tema de las páginas es claro y el reproductor es oscuro.
- Con un lado útil menor de 600 puntos, los controles centrales se distribuyen en cinco posiciones. Reproducir puede alcanzar 54 puntos de diámetro. La fila de herramientas dispone de 48 puntos de altura. La velocidad opcional y los márgenes de los temas se incluyen en el cálculo del ancho.

## Cambios incorporados desde 0.5.0-android.6

- La interfaz de reproducción usa una fila para las pestañas en teléfonos con lado útil menor de 600 puntos. Las etiquetas admiten dos líneas. La información de calidad se consulta en **⋯**.
- El desplazamiento vertical puede empezar en filtros o carruseles. Las secciones finitas terminan cuando se agotan los datos. La búsqueda agrupa pistas por identificador y carga más canciones al final para mantener estables las secciones de listas y pódcasts.
- El reconocimiento requiere permiso para escuchar el entorno durante un máximo de 12 segundos. Al cancelar o abandonar la actividad se interrumpe la captura. La huella se envía al servicio no oficial de Shazam. No se graba el audio interno de otras aplicaciones.
- Atajos de teclado se oculta en Ajustes. El selector de iconos activa un alias del lanzador. Según el fabricante, la pantalla de inicio puede tardar en refrescarse o conservar un acceso antiguo.
- Imagen en imagen requiere compatibilidad y permiso del sistema. Al tocar la ventana se utilizan los controles que Android muestra para la sesión activa.

## Cambios anteriores en 0.5.0-android.5

Abre el APK y pulsa **Actualizar** sobre la versión 4. Ambas usan el mismo paquete y certificado de prueba. Conserva la instalación anterior para mantener los datos y descargas.

El diseño utiliza el área útil tras descontar las barras del sistema, la cámara y el teclado. Las medidas de la tabla son puntos lógicos para el tema normal. Los márgenes de los temas flotantes se suman aparte.

| Espacio disponible | Distribución al navegar |
| --- | --- |
| Menos de 720 puntos de ancho o de 560 de alto | Accesos inferiores a Inicio, Explorar, Biblioteca y Más. El menú lateral sigue disponible. |
| Altura de 480 puntos o más con accesos inferiores | La navegación ocupa 60 puntos. Con canción, el reproductor añade 62. |
| Altura inferior a 480 puntos | Iconos sin etiquetas. Con canción y al menos 560 puntos de ancho útil en la barra, se comparte una fila de 62 puntos. |
| A partir de 720 × 560 puntos | Panel lateral con ancho ajustado al espacio, varias columnas y controles completos. |

**Más** muestra las herramientas del reproductor. Al tocar la canción o deslizarla hacia arriba se abre la vista de reproducción. Por debajo de 320 puntos de ancho en la fila de la canción, Anterior queda disponible en los controles completos. La barra de progreso mantiene su función de búsqueda.

Los encabezados de secciones se adaptan al ancho de la página. Las portadas de álbum y lista se centran cuando van sobre el título. Las pestañas de Biblioteca se recorren horizontalmente y los menús largos de pistas y tarjetas admiten desplazamiento vertical.

## Cambios anteriores en 0.5.0-android.4

La actualización de prueba usa el mismo paquete y certificado que la versión 3. Abre el APK y pulsa **Actualizar** para conservar los datos.

- **Control de la reproducción.** Desde la notificación, Anterior va directamente a la pista previa. Si es la primera, vuelve al inicio. Siguiente mantiene el orden de la cola. El reproductor interno conserva su comportamiento original. La sesión multimedia recibe saltos de diez segundos en ambos sentidos y posiciones absolutas desde el deslizador, incluso en pausa. La vista compacta solicita anterior, reproducir o pausar y siguiente. La vista expandida incluye retroceso y avance. En Android 13 y posteriores se publican también como acciones personalizadas de la sesión. La interfaz del sistema elige el espacio y los controles que muestra. La búsqueda requiere una duración conocida y un flujo que admita desplazamiento.
- **Reproducción en segundo plano.** Al minimizar Aeri o bloquear la pantalla, Android puede suspender el dibujo. Los eventos de audio, red y controles despiertan ahora directamente el bucle nativo. [NativePlayer](../src/ui/android_player.rs) usa la misma cola y procesa sus eventos entre llamadas del sistema, sin abrir una ventana, dibujar fotogramas ni iniciar un segundo reproductor. El servicio mantiene activa la CPU durante la reproducción y la carga entre pistas, sin encender la pantalla. Libera ese bloqueo al pausar o salir. La sesión permanece en primer plano durante 30 segundos tras la pausa para permitir una reanudación rápida.
- **Inicio.** Tras medir las secciones de la página, las que están lejos del área visible conservan su espacio sin reconstruir sus tarjetas. Las mediciones se renuevan al cambiar el ancho, la densidad o el contenido. También se evita copiar la tabla de animaciones al dibujar cada sección.
- **Alcance.** El cambio cubre cambiar de aplicación, volver al escritorio y apagar la pantalla mientras Aeri sigue abierta. Quitar la tarea de recientes, forzar la detención o la destrucción del proceso por el sistema pueden detener la reproducción. La aplicación no solicita excepciones al ahorro de batería.

## Cambios anteriores en 0.5.0-android.3

El APK de prueba conserva el identificador de aplicación y el certificado de la entrega 2. El código de versión sube de 2 a 3. Si tienes instalada esa entrega, abre el APK y pulsa **Actualizar**. Desinstalar puede borrar tus datos y descargas. Si Android indica que la firma es incompatible, comprueba la procedencia de la instalación.

| Problema de la captura | Ajuste en Android |
| --- | --- |
| La hora y los iconos cubren la búsqueda. | El fondo conserva el tamaño de la pantalla. Los paneles se dibujan dentro de los márgenes de Android y se oscurece el fondo bajo el reloj. Si la sugerencia se corta, el buscador muestra «Buscar» en español. |
| Las herramientas quedan pegadas al indicador de gestos. | El reproductor se coloca dentro del área útil. Los márgenes se vuelven a consultar cuando Aeri recupera el foco, por ejemplo después de cambiar el modo de navegación del sistema. |
| Los diez filtros ocupan cuatro filas. | Desliza la fila de filtros a izquierda o derecha para recorrer todas las opciones. Toca un filtro para seleccionarlo. |
| En las recomendaciones queda un hueco a la derecha. | Las filas de portadas cuadradas se ajustan al ancho disponible. A partir de 248 puntos útiles caben al menos dos portadas si hay suficientes elementos. Las pantallas más amplias admiten más columnas. Las miniaturas de vídeo mantienen su formato panorámico. |
| El reproductor reserva una fila vacía. | Sin pista cargada se liberan 48 puntos de altura. Al cargar una canción reaparece la fila de información. Pausar la reproducción la conserva. |
| El teclado puede tapar los resultados en horizontal. | Si el margen inferior supera 100 puntos y quedan menos de 235 puntos de altura, la barra de reproducción se oculta temporalmente. Vuelve al cerrar el teclado. |

La entrega 2 ya leía los márgenes del sistema, pero egui asignaba toda la ventana al contenedor raíz. Ahora [android_layout.rs](../src/ui/android_layout.rs) delimita el espacio y el recorte de los paneles en las mismas coordenadas que los eventos táctiles. Los cambios de esta entrega se concentran en la interfaz y sus pruebas. Se conservan las integraciones y limitaciones indicadas más abajo.

## Cambios anteriores en 0.5.0-android.2

- **Márgenes de pantalla.** La actividad entrega a egui las zonas que Android reserva a las barras, la cámara, los gestos obligatorios y el teclado. Calcula el máximo de los espacios superpuestos por borde y añade 6 dp al recorte de cámara comunicado por Android. El cálculo se repite cuando cambian los márgenes, la orientación o el modo de ventana. En Android 9 se usan las barras y el recorte disponibles en esa versión.
- **Interfaz compacta.** La barra móvil de tres filas pasa de 162 a 144 puntos y la de dos filas, de 118 a 104. Se ajustan también los márgenes y la carátula de las colecciones. El ancho de la ventana sigue determinando cuándo se muestra la barra lateral.
- **Carátula e isla flotante.** El cliente busca la imagen en la canción descargada, la caché y la red. La imagen cuadrada de hasta 256 píxeles se procesa en segundo plano y se vincula a la pista actual. Se entrega como imagen grande a la notificación y como bitmap a MediaSession. Los fabricantes controlan si aparece una isla multimedia y pueden usar interfaces propias. Aeri aprovecha los datos y márgenes que publica Android. Si el fabricante no comunica el tamaño de una isla expandida, el sistema no permite garantizar espacio para ella.
- **Vídeo.** En los flujos H.264 con parámetros de inicio compatibles se intenta abrir MediaCodec por hardware. Si el dispositivo no lo admite o falla la entrega de imágenes YUV, el reproductor conserva OpenH264. Se mantienen la selección de calidad, la sincronización con el audio, la imagen en imagen y los efectos originales. El lector analiza cada bloque de metadatos del fragmento MP4 una sola vez. Durante la reproducción puede anticipar un fragmento comprimido de hasta 6 MiB cerca del cambio de segmento.
- **Memoria.** A 1280 × 720 se encolan hasta 5 fotogramas RGBA y a 1920 × 1080 hasta 2, frente a los 12 anteriores. La cola a 720p pasa de unos 42,2 a 17,6 MiB. El presupuesto de la caché de imágenes comprimidas pasa de 32 a 16 MiB y el de texturas de 64 a 40 MiB. Las descargas de miniaturas simultáneas bajan de 8 a 4. Son límites de esas estructuras. El consumo total, la batería y la fluidez dependen del dispositivo y siguen pendientes de medición.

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
| Archivos | El selector de documentos usa copias temporales privadas para los lectores y escritores originales. La carpeta de descargas se limita al almacenamiento de la aplicación, interno o externo. Desinstalar puede eliminar los datos y descargas. |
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

La verificación de la entrega 4 también ejecuta las pruebas originales del modelo, la cola y el orden aleatorio con tipos auxiliares mínimos para la interfaz y Jam. Simula eventos sucesivos de reproducción en el bucle nativo sin fotogramas y comprueba el estado del servicio al cambiar de pista durante el arranque, adelantar en pausa y reanudar. En una página de prueba de 80 secciones, tras la medición inicial, se recalcularon 4 a mitad del recorrido manteniendo una altura de 21 236 puntos. Este resultado mide llamadas de distribución en una prueba de egui. Los tiempos de fotograma y el consumo de batería requieren un dispositivo real.

## Comprobaciones específicas de la actualización 9

1. Actualiza sobre la 8 y verifica sesión, cola, preferencias y reproducción de archivos previos. Cambia la carpeta y guarda un tema en una subcarpeta interna. Repite con una tarjeta montada y una de solo lectura. Comprueba el formato en la información del tema.
2. Rechaza y acepta una descarga con datos. Cambia de Wi-Fi a datos en una lista en curso. Prueba Wi-Fi con portal cautivo y recupera Internet. Comprueba con un monitor de tráfico que el ahorro interrumpa el vídeo y conserve letras, carátulas y audio. Desactívalo y comprueba el selector.
3. Envía consultas con tildes, predicción, lupa, teclado físico y micrófono. Deniega el permiso, cancela el dictado y prueba un dispositivo sin proveedor de voz. Gira un teléfono y una tablet con el teclado abierto. Repite durante la reproducción.
4. Pulsa Inicio, bloquea, controla la reproducción y deja terminar la canción. Retira Aeri de Recientes y repite con «Cerrar todo». Comprueba que la sesión y el sonido cesen y que el servicio no vuelva a arrancar. Algunos fabricantes retienen en Recientes las apps protegidas.
5. Comprueba que la consulta manual falle sin Wi-Fi y en una red cautiva. Por Wi-Fi validado, una entrega pública anterior no debe ofrecerse. Con una publicación superior auténtica, prueba el aviso, la interrupción de la red en pleno APK, el rechazo del permiso y la actualización sobre la instalación existente. El programador puede retrasar la tarea si faltan red o batería.

## Comprobaciones específicas de la actualización 8

1. Con la aplicación en vertical y horizontal, escribe una consulta con tildes, borra un carácter y elige una sugerencia. Repite enviando con la lupa y con la tecla Buscar. Verifica que la barra permanezca en su sitio y que haya una sola consulta por envío.
2. Desliza desde una portada en Inicio y suelta el dedo. Repite en Explorar, Biblioteca, búsqueda y una lista. Comprueba la inercia vertical y que puedas recorrer las filas horizontalmente.
3. Reproduce una canción con vídeo. Toca la imagen para ver los controles, arrastra la barra de tiempo, cambia de pista y prueba el botón de pantalla completa, el doble toque sobre la imagen y Atrás.
4. En Android 12 o posterior, abre PiP, cambia el tamaño con dos dedos o con un doble toque si el sistema lo permite y regresa a Aeri. Comprueba las proporciones tanto en pausa como en reproducción.

## Comprobaciones específicas de la actualización 7

1. Con un tema claro, abrir una pista y revisar el color detrás del reloj y del indicador de gestos. Confirmar que la barra inferior sigue siendo oscura al abrir Letras.
2. Cambiar a navegación por botones desde Ajustes del sistema y regresar a Aeri. Repetir en sentido inverso. Comprobar las dos orientaciones horizontales, el teclado y la barra de tareas de la tablet.
3. Probar anterior, siguiente, pausa, aleatorio y repetir desde sus bordes. Abrir también volumen, salida, letras, cola y ventana flotante con la velocidad activada y desactivada.

## Comprobaciones específicas de la actualización 6

1. En un teléfono de 720 × 1600, alterna Letras, A continuación, Relacionados y Comentarios. Cambia de canción a vídeo y gira el teléfono. Comprueba que se pueden tocar la última pestaña y las filas de la cola. Repite en tablet.
2. Desliza hacia arriba sobre filtros y portadas en Inicio, Explorar, Biblioteca y Relacionados. Comprueba el impulso al soltar, el desplazamiento lateral y el fin de las páginas.
3. Busca una canción por nombre y artista, cambia de consulta rápidamente y revisa la carga de resultados al final. Comprueba también la biblioteca y las subidas.
4. Deniega y concede el permiso de micrófono. Reproduce música en un altavoz externo. Cancela un intento y cambia de aplicación en otro. Comprueba que el indicador de micrófono se apaga y que la reproducción anterior se recupera cuando corresponde.
5. Cambia el icono, abre Aeri desde el nuevo acceso y restaura el original. Comprueba que Atajos de teclado ya no aparece en Ajustes ni al filtrar.
6. Abre imagen en imagen con audio, vídeo horizontal y vídeo vertical. Pausa, avanza, vuelve a pantalla completa y bloquea el equipo. Comprueba los controles de notificación y el paso automático de pista.

## Comprobaciones específicas de la actualización 5

1. En vertical, abrir Inicio sin canción y tocar cada destino. Reproducir una pista, tocar la carátula, volver y probar Más y Atrás. Comprobar que la cola y la posición se conservan.
2. Cambiar entre navegación por gestos y botones. Girar el dispositivo, abrir el teclado en Buscar y volver a la página sin teclado. Revisar el margen de la cámara a ambos lados.
3. En Biblioteca, deslizar hasta Descargas y volver a la primera pestaña. Abrir un álbum y un artista con títulos largos. Comprobar que todos los botones y la última opción de cada menú quedan accesibles.
4. En tablet, cambiar la orientación y el tamaño de la ventana. Revisar la barra lateral, la cola y la distribución de las portadas con el tema normal y uno flotante.

Las pruebas automatizadas ejercitan la geometría de la barra para anchos entre 232 y 1024 puntos y cinco alturas. Simulan pulsaciones en las cuatro zonas de navegación, la canción y tres controles de reproducción en dos orientaciones. La validación visual y la respuesta del reproductor en Android siguen pendientes de prueba en hardware.

## Comprobaciones específicas de la actualización 4

1. Reproducir una lista de al menos cuatro pistas con repetición y aleatorio desactivados. Pasar a otra aplicación. Desde la notificación, avanzar una pista, esperar más de tres segundos y pulsar anterior. Verificar el audio, el título y la portada.
2. Expandir la notificación. Adelantar y retroceder diez segundos. Arrastrar el deslizador, pausar, moverlo de nuevo y reanudar. Comprobar la posición real. Repetir en la pantalla de bloqueo.
3. Dejar terminar dos pistas consecutivas con la pantalla apagada y volver a Aeri. Confirmar que la cola avanzó exactamente dos veces. Repetir con descargas locales, reproducción en línea, repetición de una pista, transición entre pistas y temporizador de apagado.
4. Desplazarse rápidamente por Inicio en ambos sentidos. Verificar que se puede cambiar de filtro, rotar y abrir las tarjetas tras volver a su sección. Comparar tiempos de fotograma con la versión 3 en el mismo teléfono.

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
5. Verificar descargas, reproducción de archivos guardados, importación de letras, temas y exportaciones. Comprobar cancelación del selector y falta de espacio.
6. Comparar esta compilación y la anterior en el mismo equipo y con la misma conexión. Medir el tiempo hasta la primera imagen y las pausas a 360p, 480p, 720p y 1080p. Probar búsquedas al inicio y al final del vídeo y cambios de calidad. Medir arranque, tiempos de fotograma, batería, memoria y cortes de audio durante desplazamiento, rotación y reproducción prolongada. Comparar cada incidencia con la misma versión de escritorio.

En el entorno de compilación no había dispositivo Android ni emulador operativo. Tampoco se ejecutó la suite completa de escritorio, que requiere dependencias de desarrollo de ALSA, GTK y WebKitGTK en Linux.
