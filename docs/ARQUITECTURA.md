# Arquitectura de Aeri Android

El punto de entrada es una actividad nativa. La interfaz y la cola comparten el código Rust de Aeri. Android se encarga de los servicios del dispositivo mediante Java y JNI.

```mermaid
flowchart TD
    U["Pantalla táctil"] --> A["AeriActivity"]
    A <-->|JNI| R["Rust · android_main"]
    R --> E["eframe y egui"]
    E <--> Q["Estado y cola de Aeri"]
    M["Controles de Android"] <--> S["Playback y MediaSession"]
    S <-->|JNI| R
    R <--> Q
    Q <--> B["Cliente de YouTube Music"]
    Q <--> D["Archivos locales"]
    Q --> P["Audio · rodio y CPAL"]
    Q --> V["Vídeo · MediaCodec u OpenH264"]
    P -->|Eventos de pista| Q
```

## De la pantalla a la música

1. [AeriActivity](../android/java/app/aerimusic/android/AeriActivity.java) carga la biblioteca nativa. [android_main](../src/android/mod.rs) prepara el contexto y llama al [arranque compartido](../src/app.rs).
2. [Edges](../android/java/app/aerimusic/android/Edges.java) recibe los márgenes del sistema. [android_layout.rs](../src/ui/android_layout.rs) aplica el área útil y [responsive.rs](../src/ui/responsive.rs) calcula columnas, paneles y controles según el tamaño en puntos lógicos.
3. Una acción del usuario actualiza la [cola](../src/ui/queue.rs). El [backend](../src/backend.rs) resuelve las solicitudes de contenido. El [motor de audio](../src/audio.rs) comunica los cambios de estado y el final de cada pista.
4. [Playback](../android/java/app/aerimusic/android/Playback.java) publica la carátula, el título, la duración y los controles del sistema. Las órdenes vuelven a Rust mediante [JNI](../src/android/mod.rs) y se aplican a la misma cola.

## Android TV y Google TV

[variant.rs](../android/variant.rs) genera los metadatos de cada edición y empaqueta las bibliotecas por arquitectura. La variante móvil usa `arm64-v8a` y la de TV incluye también `armeabi-v7a`. Cada carpeta incluye su propia pareja de `libaeri.so` y `libc++_shared.so`. Ambas variantes mantienen el identificador, la firma y el código de versión para conservar los datos al cambiar de instalador.

En el APK de TV, el empaquetador Rust activa `android-tv` para las dos arquitecturas. Omite los bloques `mobile-only` del puente Android, la clase `MusicTree` y las declaraciones de micrófono. La interfaz excluye el dictado y las descargas de música. Las preferencias, el registro y la sesión usan la carpeta privada de la aplicación. Su ruta sigue disponible para las tareas que acaban al recrearse la actividad.

La copia local de [egui_glow 0.37.0](../vendor/egui_glow/build.rs) cambia solo en TV la condición de precisión de los dos shaders. Comprueba si está definida `GL_FRAGMENT_PRECISION_HIGH` sin evaluar numéricamente su contenido. Las demás compilaciones usan los shaders originales.

La edición de TV inicia la ventana con `stateAlwaysHidden|adjustNothing`. El editor de texto permanece invisible hasta que se solicita desde Rust. Se evita que winit pida otra conexión de entrada sobre la superficie nativa. Al cambiar el foco o el área de contenido, winit solicita un nuevo dibujo. Los márgenes que ocuparían toda la ventana se descartan para ese fotograma.

En un contexto ES 2, [el dibujante de TV](../vendor/egui_glow/src/painter.rs) usa índices de 16 bits y el manejo de atributos sin VAO. Las mallas grandes se dividen antes de enviarlas a la GPU. Se omiten los efectos que necesitan ES 3 y se conserva el degradado de respaldo de Aeri. Los contextos ES 3 mantienen los índices de 32 bits y los efectos originales.

El proceso independiente de actualizaciones lee las constantes de distribución generadas al compilar. Busca `Aeri-Android-TV.apk` para TV y `Aeri-Android-arm64.apk` para móvil. Si falta el archivo esperado, el proceso espera a la siguiente comprobación.

El punto de entrada Rust consulta el modo de interfaz de Android mediante el NDK. En modo televisión, [tv.rs](../src/ui/tv.rs) ajusta los puntos lógicos a la superficie de dibujo y reserva el mayor margen entre los insets del sistema y el 4,5 % de cada eje. Un panel 4K puede entregar una superficie Full HD. La ventana flotante sigue usando sus dimensiones propias.

[NativePlayer](../src/ui/android_player.rs) convierte las teclas del mando en movimientos y pulsaciones sobre los controles que egui dibujó en el pase anterior. Los paneles registran su zona de desplazamiento. El foco recuerda hasta doce vistas y se recalcula al recibir eventos o durante una transición breve. Los editores conservan la entrada de texto y Android gestiona Inicio. La aplicación reutiliza el reproductor y la integración Android existentes.

## Interfaz táctil

[android_bar.rs](../src/ui/android_bar.rs) utiliza los mismos destinos, acciones de reproducción y carátulas que [shell.rs](../src/ui/shell.rs). La estructura `Dock` de [android_layout.rs](../src/ui/android_layout.rs) determina el espacio reservado por el panel inferior y las zonas táctiles. La barra compacta comparte el control de reproducción, la posición y el gesto vertical con la vista completa. Al expandirla, se recuperan las herramientas del reproductor original. La distribución se recalcula con las dimensiones útiles de la ventana en cada orientación.

## Filtro de playlists

[El filtro](../src/ui/find.rs) identifica al editor por la playlist. Al cambiar el área visible, [la capa de distribución](../src/ui/android_layout.rs) pide al contenedor que desplace el campo hacia la zona útil. El ajuste es inmediato mientras se edita para evitar que dos movimientos sucesivos desplacen el buscador fuera de la pantalla. El desplazamiento táctil conserva su inercia.

[El puente de entrada](../src/android/mod.rs) envía la posición visible y el identificador del filtro al [editor nativo](../android/java/app/aerimusic/android/PlaylistEditor.java). Aeri dibuja el texto y convierte las posiciones UTF-16 del cursor y la selección a los índices de caracteres de egui. El mismo EditText conserva la composición y la selección al moverse. Cuando el filtro sale del área visible, el editor queda temporalmente fuera de pantalla y conserva el foco. El campo se reinicializa al cambiar de lista o pulsar el botón de borrar.

[La búsqueda local](../src/android/playlist.rs) normaliza los títulos, artistas y álbumes de la lista abierta. Conserva los índices originales de las pistas. La clave incluye los datos de cada canción para detectar cambios de metadatos incluso si el identificador sigue igual. El editor de Android es el único que modifica el texto mientras se escribe.

## Cuenta activa en Android

[El backend](../src/backend.rs) y [la integración de Spotify](../src/transfer/mod.rs) coordinan el cambio de sesión después de validar la nueva cuenta. Las consultas de red se hacen fuera del bloqueo. El cierre de Spotify invalida las respuestas pendientes y el cierre de YouTube Music utiliza la limpieza habitual de listas, favoritos e Inicio. En instalaciones con dos sesiones guardadas se conserva YouTube Music. La transferencia por enlace público puede usar el cliente anónimo de Spotify.

## Integraciones con Android

- [Launcher](../android/java/app/aerimusic/android/Launcher.java) cambia los alias que apuntan a la misma actividad. Desde Android 13 aplica los cambios juntos. En versiones anteriores habilita primero el nuevo.
- [AeriActivity](../android/java/app/aerimusic/android/AeriActivity.java) gestiona en teléfonos y tablets el permiso de micrófono y entrega a Rust bloques de hasta 800 muestras mono PCM de 16 bits a 16 kHz. La captura se invalida al pausar la actividad. El [reconocedor](../src/recognize/mod.rs) genera la huella y consulta los servicios de identificación y búsqueda.
- [ytm_pages](../src/ytm_pages.rs) interpreta las respuestas de secciones y los comandos de continuación. El cliente descarta las respuestas de paginación que ya no corresponden al token solicitado.
- En imagen en imagen, la pausa de Android permite dibujar si la actividad aún está iniciada y la superficie sigue disponible. [mini](../src/ui/mini.rs) encaja la imagen completa en la ventana y vuelve a calcular su proporción al cambiar el vídeo.

## Cuando la actividad está en segundo plano

El adaptador incorpora una llamada en el [bucle de Android de winit](../vendor/winit/src/platform_impl/android/mod.rs). [NativePlayer](../src/ui/android_player.rs) atiende los canales de audio, red y sesión en el hilo propietario de la aplicación aunque la ventana esté suspendida. Los eventos despiertan el bucle nativo. Los temporizadores de reproducción determinan cuánto puede esperar si no hay eventos.

El servicio de reproducción usa un bloqueo parcial de CPU mientras reproduce. La pantalla puede apagarse. Al pausar se libera el bloqueo y se mantiene la sesión en primer plano durante un periodo de gracia de 30 segundos. Destruir la actividad detiene el servicio.

## Inicio y vídeo

Inicio mide cada sección y conserva una zona de 64 puntos alrededor del área visible para las sombras y la aparición de las tarjetas. Las secciones lejanas reservan su espacio. Un cambio de anchura, escala o contenido invalida la medición correspondiente. El cálculo vive en [android_layout.rs](../src/ui/android_layout.rs) y se aplica en [pages.rs](../src/ui/pages.rs).

El reproductor de [vídeo](../src/video.rs) puede utilizar [MediaCodec](../android/java/app/aerimusic/android/Avc.java) para H.264. La [capa móvil](../src/video_mobile.rs) trata los planos YUV y limita los fotogramas en memoria. OpenH264 queda disponible como respaldo.

## Qué se conserva del proyecto original

Los directorios de escritorio, servicios auxiliares y sitio web forman parte de la distribución del código original. El [archivo de GitHub de escritorio](upstream/github/) conserva sus flujos de trabajo y plantillas. Están fuera de la ruta de ejecución de GitHub Actions para evitar que este repositorio publique instaladores o el sitio web del proyecto base.

## Redes y reproducción

[Connections](../android/java/app/aerimusic/android/Connections.java) comunica a [Rust](../src/android/network.rs) la red activa y la preferencia de ahorro guardada. Se usa la clave anterior y el valor predeterminado es falso. Cambiar solo el ahorro conserva las conexiones. Android comunica las capacidades de la red predeterminada y se descartan eventos tardíos de la anterior. Una nueva ruta validada permite reintentar las lecturas de audio pendientes dentro del límite existente. Si cambia la ruta, el cliente HTTP compartido se renueva bajo demanda y los siguientes bloques de audio dejan de usar el cliente de la ruta anterior.

El inicio de reproducción admite un segundo intento ante fallos temporales de conexión o servidor. Antes de repetir se comprueban la generación de reproducción y la cuenta. Si el inicio falla, el reproductor local conserva la canción en la cola. Una salida del decodificador antes de dos segundos en una pista de más de cinco segundos se trata como interrupción. Con duración desconocida se aplica al cierre sin avance. La recuperación existente admite hasta tres reaperturas.

Las carátulas de la notificación y de la interfaz comparten caché y coordinan lecturas simultáneas. La comprobación de letras guardadas evita buscar una duración remota cuando ya hay letra. La última búsqueda completa con datos se reutiliza hasta 60 segundos para la misma red, sesión, idioma y filtros. En datos móviles se limita la concurrencia de imágenes y bloques de audio y se conserva la preparación de la transición entre canciones.

La [política de red](../src/android/policy.rs) limita las lecturas anticipadas del audio en datos móviles. Cada lector activo puede pedir su bloque y los dos siguientes, o su segmento HLS y los tres siguientes. [El búfer](../src/stream.rs) conserva su política de caché y vuelve a evaluar la red al pedir otro bloque. Los saltos despiertan a los trabajadores incluso si la nueva posición ya está en memoria. La preparación de la pista siguiente puede empezar cuando hay suficiente audio en esa ventana. Las descargas explícitas y las fuentes personales conservan su comportamiento.

Al dejar de dibujar, el bucle nativo libera el decodificador de vídeo y suspende el análisis del espectro. El PiP visible mantiene su superficie. En páginas estáticas, el [temporizador](../src/ui/android_schedule.rs) solicita actualizar el progreso cada 100 a 250 ms. Tras cinco segundos sin actividad se cierra la salida de audio local, que se abre al reanudar. Los altavoces remotos mantienen el intervalo de 30 segundos.

En Android, [la salida PCM](../src/android/pcm.rs) mantiene una reserva acotada de unos 120 ms a las frecuencias habituales. La salida predeterminada usa el búfer adaptable de AAudio y consulta la frecuencia multimedia del sistema. En Android 13 o posterior se tiene en cuenta la salida A2DP o LE activa cuando declara sus frecuencias. El hilo que prepara las muestras solicita prioridad de audio. Si la reserva se agota, una rampa de 2 ms por canal reduce los chasquidos sin avanzar la fuente. El mezclador y los efectos se ejecutan fuera de la llamada de audio del dispositivo. Si la canción empieza con menos de cinco segundos disponibles, la preparación inicial puede esperar hasta 650 ms por el segundo bloque. Los archivos locales completos y los saltos de posición omiten esa espera.

## Descargas de música en teléfonos y tablets

[MusicTree](../android/java/app/aerimusic/android/MusicTree.java) solicita el acceso de lectura y escritura mediante el selector de directorios del sistema. El permiso se conserva para reproducir los documentos anteriores al cambiar de destino. Android decide qué ubicaciones se pueden autorizar. Aeri usa el formato original de mejor calidad disponible. La cola procesa una pista a la vez y da prioridad al audio en curso.

El escritor original prepara el archivo temporal con las etiquetas y la portada. [El puente de documentos](../src/android/music.rs) publica el archivo en el directorio elegido y guarda una referencia privada a su URI. Las letras se conservan por separado para escucharlas sin conexión. El reproductor abre el descriptor del proveedor y también admite los archivos privados de versiones anteriores. Los APK de actualización tienen un flujo independiente.

## Actualizaciones

[UpdateTransfer](../android/java/app/aerimusic/android/UpdateTransfer.java) identifica el archivo parcial por el SHA-256 esperado. Solo añade bytes si el servidor confirma el intervalo exacto. Si devuelve el cuerpo completo, la escritura comienza desde cero. La descarga manual y la programada comparten la misma exclusión mutua. El proveedor de instalación únicamente expone el APK después de verificarlo completo.

[UpdateJob](../android/java/app/aerimusic/android/UpdateJob.java) se ejecuta en un proceso independiente del motor de audio. La tarea periódica persiste tras reiniciar el dispositivo y requiere Wi-Fi. La consulta comprueba además que Android haya validado el acceso a Internet. Si se deniegan las notificaciones, el aviso se puede mostrar al volver a la aplicación.

[Updates](../android/java/app/aerimusic/android/Updates.java) consulta la última publicación estable de este repositorio. Las solicitudes y redirecciones HTTPS quedan ligadas a la misma red. Antes de entregar el APK al sistema, comprueba el tamaño, el SHA-256 de GitHub, el nombre del paquete, el código creciente de versión, la etiqueta, el SDK mínimo, las bibliotecas de cada arquitectura de la edición, su compatibilidad con el sistema y la coincidencia del certificado con la instalación actual. Un proveedor privado comparte únicamente el APK verificado en lectura con el instalador de Android. Las instalaciones hechas con otra clave no son intercambiables.

La tarea se programa cada seis horas. Si cambia la red, Aeri cancela la transferencia. Vuelve a verificar la copia privada antes de reutilizarla. En Android 12 o superior, si Aeri cuenta con permiso, solicita una instalación sin intervención a PackageInstaller. Si el sistema exige confirmación, se conserva el APK y se ofrece el flujo manual. Aeri verifica el Wi-Fi al iniciar la entrega. Android controla la fase posterior.

## Vídeo e idioma

La [caché de vídeo](../src/android/video_cache.rs) permite reutilizar una vez los formatos H.264 presentes en la respuesta de audio durante 90 segundos. Guarda hasta dos respuestas en memoria y distingue canción, visitante, conexión y proxy. Cuando falla la vía directa y funciona HLS, se da prioridad a los segmentos en los siguientes intentos.

El idioma de la interfaz se comparte con los diálogos nativos y el proceso de actualización mediante [AppLanguage](../android/java/app/aerimusic/android/AppLanguage.java). El contenido recibido de YouTube Music puede venir en otro idioma.
