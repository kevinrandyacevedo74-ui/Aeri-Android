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
    Q <--> D["Archivos y descargas"]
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

## Integraciones de la versión 6

- [Launcher](../android/java/app/aerimusic/android/Launcher.java) cambia los alias que apuntan a la misma actividad. Desde Android 13 aplica los cambios juntos. En versiones anteriores habilita primero el nuevo.
- [AeriActivity](../android/java/app/aerimusic/android/AeriActivity.java) gestiona el permiso de micrófono y entrega a Rust bloques de hasta 800 muestras mono PCM de 16 bits a 16 kHz. La captura se invalida al pausar la actividad. El [reconocedor](../src/recognize/mod.rs) genera la huella y consulta los servicios de identificación y búsqueda.
- [ytm_pages](../src/ytm_pages.rs) interpreta las respuestas de secciones y los comandos de continuación. El cliente descarta las respuestas de paginación que ya no corresponden al token solicitado.
- En imagen en imagen, la pausa de Android permite dibujar si la actividad aún está iniciada y la superficie sigue disponible. [mini](../src/ui/mini.rs) encaja la imagen completa en la ventana y vuelve a calcular su proporción al cambiar el vídeo.

## Cuando la actividad está en segundo plano

La entrega 4 incorpora una llamada en el [bucle de Android de winit](../vendor/winit/src/platform_impl/android/mod.rs). [NativePlayer](../src/ui/android_player.rs) atiende los canales de audio, red y sesión en el hilo propietario de la aplicación aunque la ventana esté suspendida. Los eventos despiertan el bucle nativo. Los temporizadores de reproducción determinan cuánto puede esperar si no hay eventos.

El servicio de reproducción usa un bloqueo parcial de CPU mientras reproduce. La pantalla puede apagarse. Al pausar se libera el bloqueo y se mantiene la sesión en primer plano durante un periodo de gracia de 30 segundos. Destruir la actividad detiene el servicio.

## Inicio y vídeo

Inicio mide cada sección y conserva una zona de 64 puntos alrededor del área visible para las sombras y la aparición de las tarjetas. Las secciones lejanas reservan su espacio. Un cambio de anchura, escala o contenido invalida la medición correspondiente. El cálculo vive en [android_layout.rs](../src/ui/android_layout.rs) y se aplica en [pages.rs](../src/ui/pages.rs).

El reproductor de [vídeo](../src/video.rs) puede utilizar [MediaCodec](../android/java/app/aerimusic/android/Avc.java) para H.264. La [capa móvil](../src/video_mobile.rs) trata los planos YUV y limita los fotogramas en memoria. OpenH264 queda disponible como respaldo.

## Qué se conserva del proyecto original

Los directorios de escritorio, servicios auxiliares y sitio web forman parte de la distribución del código original. El [archivo de GitHub de escritorio](upstream/github/) conserva sus flujos de trabajo y plantillas. Están fuera de la ruta de ejecución de GitHub Actions para evitar que este repositorio publique instaladores o el sitio web del proyecto base.
