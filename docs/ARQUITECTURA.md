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

## Interfaz táctil

[android_bar.rs](../src/ui/android_bar.rs) utiliza los mismos destinos, acciones de reproducción y carátulas que [shell.rs](../src/ui/shell.rs). La estructura `Dock` de [android_layout.rs](../src/ui/android_layout.rs) determina el espacio reservado por el panel inferior y las zonas táctiles. La barra compacta comparte el control de reproducción, la posición y el gesto vertical con la vista completa. Al expandirla, se recuperan las herramientas del reproductor original. La distribución se recalcula con las dimensiones útiles de la ventana en cada orientación.

### Miniaturas y listas

[La caché de imágenes](../src/images/byte_cache.rs) registra los bytes de imágenes listas y el número de peticiones pendientes al iniciar, completar, eliminar o vaciar entradas. Cada petición tiene un número que se conserva aunque se limpie la caché. Un resultado tardío queda descartado si una petición posterior ocupa la misma dirección. El límite de memoria sigue siendo de 16 MiB en Android antes de convertir las imágenes en texturas.

Los resultados filtrados de una playlist comparten una secuencia inmutable de índices entre la lista, el contador y la barra de selección. La barra utiliza referencias a las canciones mientras se dibuja. Las acciones de cola, valoración, descarga y adición a playlists reciben copias en el orden mostrado.

## Buscador principal de Android

El buscador principal y el filtro de playlists comparten un único `EditText` nativo. Rust dibuja la consulta y la selección en la barra original. El teclado recibe el texto editable completo, conserva la composición al cambiar el área visible y entrega al buscador cada cambio de valor o selección.

El prefijo `s` separa la sesión de búsqueda principal de los identificadores numéricos de playlist. Las acciones JNI 12 y 13 llevan respectivamente una edición y el texto final al pulsar Buscar. Rust consume el envío una sola vez y descarta las ediciones pendientes al borrar la consulta o cambiar de sesión. El dictado usa su canal independiente.

## Filtro de playlists

El editor envía el texto completo y los dos extremos de la selección UTF-16 en un único evento. El filtro consume el último estado de la playlist activa antes de pintar. La consulta vacía invalida los resultados anteriores. Las teclas de borrado que llegan por la conexión de entrada se entregan al editor de Android.

[El filtro](../src/ui/find.rs) identifica al editor por la playlist. Al cambiar el área visible, [la capa de distribución](../src/ui/android_layout.rs) pide al contenedor que desplace el campo hacia la zona útil. El ajuste es inmediato mientras se edita para evitar que dos movimientos sucesivos desplacen el buscador fuera de la pantalla. El desplazamiento táctil conserva su inercia.

[El puente de entrada](../src/android/mod.rs) envía la posición visible y el identificador del filtro al [editor nativo](../android/java/app/aerimusic/android/PlaylistEditor.java). Aeri dibuja el texto y convierte las posiciones UTF-16 del cursor y la selección a los índices de caracteres de egui. El mismo EditText conserva la composición y la selección al moverse. Cuando el filtro sale del área visible, el editor queda temporalmente fuera de pantalla y conserva el foco. El campo se reinicializa al cambiar de lista o pulsar el botón de borrar.

[La búsqueda local](../src/android/playlist.rs) normaliza los títulos, artistas y álbumes de la lista abierta. Conserva los índices originales de las pistas. La clave incluye los datos de cada canción para detectar cambios de metadatos incluso si el identificador sigue igual. El editor de Android es el único que modifica el texto mientras se escribe.

## Búsqueda general de canciones

[El lector de resultados](../src/ytm_pages.rs) distingue las tarjetas del carrusel de la página siguiente de canciones. [El cliente](../src/ytm.rs) comprueba que la tarjeta tenga un identificador propio de reproducción. Tras combinar y deduplicar las canciones por identificador, [el ordenamiento](../src/android/song_search.rs) compara títulos y artistas una vez por búsqueda. En caso de empate respeta la posición de YouTube Music. Las páginas siguientes se añaden al final y el filtro de cada playlist sigue siendo independiente.

## Desplazamiento y búsqueda en listas grandes

Cada colección abierta calcula una vez su duración total, duración máxima, presencia de reproducciones y número de pistas explícitas. La revisión del resumen identifica la lista tanto en el índice de búsqueda como en los resultados ordenados y en la comprobación de descargas. Esta última también conserva la carpeta y el estado de los archivos en su clave. Cualquier cambio en las pistas debe pasar por `Opened::edit` o reemplazar la colección completa, incluso al añadir páginas o reordenar sin cambiar la longitud.

En Android, las cuadrículas de canciones reservan el espacio de las columnas que quedan fuera del área visible y de un margen de 32 puntos. Conservan el alto de cada fila del tema, incluida la última columna incompleta. En la fase de medición se calcula la disposición completa.

## Estabilidad con varias consultas

El [control de carga](../src/android/load_control.rs) se aplica en cada cliente. Las búsquedas y sugerencias comparten cuatro permisos. Inicio, álbumes y playlists usan otros tres para las llamadas a `browse`. Al terminar o cancelar una petición se devuelve su permiso. Una consulta nueva sustituye a la anterior del mismo tipo, sin cancelar la paginación, la reproducción ni los cambios de la biblioteca.

Ante HTTP 429 o un 503 con `Retry-After`, Aeri suspende las consultas de ese grupo. Durante la pausa, los intentos reciben el error sin generar otra petición. Los intervalos numéricos se limitan a entre 1 y 3600 segundos. En ausencia de un número se usan cinco segundos. La espera usa un reloj monotónico y añade una demora aleatoria inferior a un segundo. Las respuestas del catálogo se limitan a 16 MiB por petición también cuando llegan comprimidas o en fragmentos.

La caché admite hasta 40 solicitudes de miniaturas en espera general y hasta 48 al incluir portadas de archivos locales. Cuando se libera espacio, la interfaz vuelve a pedir las imágenes que siguen visibles. Se conservan como máximo 256 entradas de error. El lector de carátulas de archivos procesa hasta dos a la vez.

La tarea automática consulta la redirección oficial de GitHub para `SHA256SUMS.txt` mediante HEAD. Si la versión es más reciente, fija la etiqueta para verificar los archivos de esa publicación. Si la red no permite esta consulta, se mantiene la API de GitHub como alternativa sobre la misma conexión Wi-Fi.

## Cuenta activa en Android

[El backend](../src/backend.rs) y [la integración de Spotify](../src/transfer/mod.rs) coordinan el cambio de sesión después de validar la nueva cuenta. Las consultas de red se hacen fuera del bloqueo. El cierre de Spotify invalida las respuestas pendientes y el cierre de YouTube Music utiliza la limpieza habitual de listas, favoritos e Inicio. En instalaciones con dos sesiones guardadas se conserva YouTube Music. La transferencia por enlace público puede usar el cliente anónimo de Spotify.

## Integraciones con Android

- [Launcher](../android/java/app/aerimusic/android/Launcher.java) cambia los alias que apuntan a la misma actividad. Desde Android 13 aplica los cambios juntos. En versiones anteriores habilita primero el nuevo.
- [AeriActivity](../android/java/app/aerimusic/android/AeriActivity.java) gestiona el permiso de micrófono y entrega a Rust bloques de hasta 800 muestras mono PCM de 16 bits a 16 kHz. La captura se invalida al pausar la actividad. El [reconocedor](../src/recognize/mod.rs) genera la huella y consulta los servicios de identificación y búsqueda.
- [ytm_pages](../src/ytm_pages.rs) interpreta las respuestas de secciones y los comandos de continuación. El cliente descarta las respuestas de paginación que ya no corresponden al token solicitado.
- En imagen en imagen, la pausa de Android permite dibujar si la actividad aún está iniciada y la superficie sigue disponible. [mini](../src/ui/mini.rs) encaja la imagen completa en la ventana y vuelve a calcular su proporción al cambiar el vídeo.

### Tema e icono de inicio

Android comunica el modo de la interfaz al arrancar, al reanudar la actividad y al cambiar la configuración. Rust conserva los bits del modo nocturno y solicita un redibujado solo cuando cambian. La selección manual mantiene su prioridad. Las barras del sistema siguen el contraste de la vista visible.

Los dieciocho accesos alternativos pasan por IconEntry, una actividad transitoria que abre AeriActivity en su propia tarea. El reproductor nunca depende del nombre del acceso elegido. En Android 13 y posteriores el gestor de paquetes cambia los accesos en bloque. En versiones anteriores se comprueba el nuevo acceso antes de desactivar el anterior.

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

## Descargas de música

[MusicTree](../android/java/app/aerimusic/android/MusicTree.java) solicita el acceso de lectura y escritura mediante el selector de directorios del sistema. El permiso se conserva para reproducir los documentos anteriores al cambiar de destino. Android decide qué ubicaciones se pueden autorizar. Aeri usa el formato original de mejor calidad disponible. La cola procesa una pista a la vez y da prioridad al audio en curso.

El escritor original prepara el archivo temporal con las etiquetas y la portada. [El puente de documentos](../src/android/music.rs) publica el archivo en el directorio elegido y guarda una referencia privada a su URI. Las letras se conservan por separado para escucharlas sin conexión. El reproductor abre el descriptor del proveedor y también admite los archivos privados de versiones anteriores. Los APK de actualización tienen un flujo independiente.

### Colores del reproductor

Para una descarga, el reproductor busca primero la portada local de la pista de la cola o de su versión de audio. Si falta, prueba las miniaturas de la caché y conserva una copia recuperada junto a los datos de la descarga. La lectura y el cálculo del fondo, el brillo y el acento se hacen fuera del hilo de interfaz. La respuesta lleva el identificador de la pista de la cola para descartar resultados tardíos.

### Playlists sin conexión

En Android, la biblioteca y la barra lateral reutilizan las tarjetas de playlist con el mismo identificador. Si falta la biblioteca remota, falla la consulta o el dispositivo pierde la conexión, el catálogo local ofrece las listas completas del canal activo según el índice de descargas. Las tarjetas se recalculan cuando cambian los archivos o la biblioteca.

Al abrir una lista o reproducirla desde una tarjeta, Aeri puede reconstruir la página habitual con las pistas en su orden original. La copia local es de solo lectura y carece de fecha de actualización. Una petición fallida conserva la copia. Al recuperar la red, la página abierta puede recibir datos del servicio sin reiniciar la cola. La copia local queda fuera de la sincronización que retira descargas obsoletas.

[El almacén de listas](../src/ui/offline_store.rs) mantiene `offline-playlists.json` en el directorio privado de Aeri. Al descargar una lista se conserva el orden original, incluidas las repeticiones, antes de agrupar los trabajos de audio. El catálogo también reconoce las listas cargadas por completo cuyas pistas se descargaron por separado. Se sigue leyendo el formato anterior. Los cambios de cuenta y canal mantienen el aislamiento de listas privadas.

Las escrituras en segundo plano comparten las listas sin cambios y sustituyen el archivo después de escribir el JSON temporal. El audio permanece en la carpeta elegida en Android. La comprobación de la cola consulta una vez cada ruta distinta y descarta los documentos que faltan. Para las filas de vídeo usa el identificador de la copia de audio local cuando corresponde.

Las letras guardadas junto al índice se conservan aparte de la caché temporal. Si se abre una lista con descargas antiguas, la recuperación automática de letras ausentes usa un único turno de trabajo, con Wi-Fi validado y el ahorro desactivado. Al cambiar de red se interrumpe la espera y la siguiente consulta queda pendiente hasta que se abra la lista de nuevo.

Las carátulas disponibles se guardan en `download-covers` junto al índice, fuera de la caché temporal. El reproductor, el fondo y la notificación comparten esa copia. Se usa el identificador de la canción también para su vídeo. Si falta la imagen, se prueban las etiquetas del archivo y se conserva la imagen recuperada. Eliminar la descarga retira la copia privada.

## Actualizaciones

La pantalla manual acepta Wi-Fi con acceso a Internet aunque falte la validación del sistema, excluyendo datos móviles, portales cautivos y VPN. Si falla la API, obtiene la etiqueta de la última publicación de GitHub, comprueba el fichero de sumas y limita la descarga al APK de esa etiqueta. Para instalarlo abre una sesión de `PackageInstaller` con confirmación del usuario. Si el instalador no admite ese procedimiento, puede entregar el APK verificado mediante una URI privada de solo lectura. La autorización y la confirmación corresponden a Android.

[UpdateTransfer](../android/java/app/aerimusic/android/UpdateTransfer.java) identifica el archivo parcial por el SHA-256 esperado. Solo añade bytes si el servidor confirma el intervalo exacto. Si devuelve el cuerpo completo, la escritura comienza desde cero. La descarga manual y la programada comparten la misma exclusión mutua. El proveedor de instalación únicamente expone el APK después de verificarlo completo.

El archivo parcial, el APK en revisión y el verificado están en un directorio privado fuera de la caché y de las copias de seguridad. La transferencia se completa después de sincronizar y cerrar el archivo. [UpdatePackage](../android/java/app/aerimusic/android/UpdatePackage.java) compara el certificado de la aplicación instalada con el del APK de solo lectura. Cuando Android omite la información de firma, se consulta también la API anterior. Si los certificados difieren, hay varios firmantes o el certificado sigue ausente, se bloquea la instalación. El archivo en revisión queda fuera del alcance del proveedor y solo se reutiliza si vuelve a pasar la comprobación de integridad.

[UpdateJob](../android/java/app/aerimusic/android/UpdateJob.java) se ejecuta en un proceso independiente del motor de audio. La tarea periódica persiste tras reiniciar el dispositivo y requiere Wi-Fi. La consulta comprueba además que Android haya validado el acceso a Internet. Si se deniegan las notificaciones, el aviso se puede mostrar al volver a la aplicación.

[Updates](../android/java/app/aerimusic/android/Updates.java) consulta la última publicación estable de este repositorio. Las solicitudes y redirecciones HTTPS quedan ligadas a la misma red. Antes de entregar el APK al sistema, comprueba el tamaño, el SHA-256 de GitHub, el nombre del paquete, el código creciente de versión, la etiqueta, el SDK mínimo, la biblioteca ARM64 y la coincidencia del certificado con la instalación actual. Un proveedor privado comparte únicamente el APK verificado en lectura con el instalador de Android. Las instalaciones hechas con otra clave no son intercambiables.

La tarea se programa cada seis horas. Si cambia la red, Aeri cancela la transferencia. Vuelve a verificar la copia privada antes de reutilizarla. En Android 12 o superior, si Aeri cuenta con permiso, solicita una instalación sin intervención a PackageInstaller. Si el sistema exige confirmación, se conserva el APK y se ofrece el flujo manual. Aeri verifica el Wi-Fi al iniciar la entrega. Android controla la fase posterior.

## Vídeo e idioma

La [caché de vídeo](../src/android/video_cache.rs) permite reutilizar una vez los formatos H.264 presentes en la respuesta de audio durante 90 segundos. Guarda hasta dos respuestas en memoria y distingue canción, visitante, conexión y proxy. Cuando falla la vía directa y funciona HLS, se da prioridad a los segmentos en los siguientes intentos.

El idioma de la interfaz se comparte con los diálogos nativos y el proceso de actualización mediante [AppLanguage](../android/java/app/aerimusic/android/AppLanguage.java). El contenido recibido de YouTube Music puede venir en otro idioma.
