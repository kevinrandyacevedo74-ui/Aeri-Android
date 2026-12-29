# Versiones de Aeri Android

## [Aeri Android 9.0.2 · Pantalla negra y teclado en TV](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v9.0.2-android.19)

- **Teclado en TV.** El editor se mantiene oculto al abrir la aplicación. Para escribir, selecciona el buscador con el mando y pulsa **OK**. Al cerrarlo, el teclado libera el foco.
- **Pantalla negra.** Aeri vuelve a dibujar al recuperar el foco o cambiar el área visible. Descarta los márgenes transitorios que cubrirían toda la ventana.
- **Compatibilidad gráfica.** Cuando el controlador entrega un contexto OpenGL ES 2, Aeri dibuja la interfaz con índices de 16 bits y usa el degradado existente. Los equipos que entregan OpenGL ES 3 conservan los efectos habituales.

## [Aeri Android 9.0.1 · Arranque en Android TV](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v9.0.1-android.18)

- **Arranque en Android TV.** Se ajustó la comprobación de precisión de OpenGL ES que provocaba el error `P0001` en algunos controladores. El cambio conserva la selección de precisión y el diseño de Google TV.
- **Almacenamiento.** Aeri comprueba su carpeta privada antes de iniciar los servicios. Si Android omite la ruta nativa, se consulta la carpeta de la actividad.
- **Edición para TV.** La búsqueda funciona por texto con el mando y el teclado del sistema. Se retiran las descargas de música, el dictado, el reconocimiento de audio y el permiso de micrófono. Se mantienen las actualizaciones de la aplicación. El APK móvil conserva estas funciones.

## [Versión 9 · Aeri Android 9.0.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v9.0.0-android.17)

- **Android TV y Google TV** tienen un instalador propio con bibliotecas ARM de 32 y 64 bits. Los teléfonos y tablets conservan el APK ARM64. Ambas ediciones comparten el código Rust, el identificador de aplicación y la firma. Al detectar el modo de televisión, Aeri ajusta la escala a la superficie HD, Full HD o 4K y deja espacio para el recorte de los bordes.
- [Descargar el APK de TV](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/download/v9.0.0-android.17/Aeri-Android-TV.apk). El actualizador de esta edición comprueba ambas arquitecturas antes de entregar el APK a Android.
- **Mando a distancia**. Las flechas mueven un marco blanco con borde negro entre los controles. Pulsa **OK** para seleccionar. En una barra deslizante, mantén **OK** y usa las flechas para ajustar el valor. **Atrás** cierra el panel o vuelve a la pantalla anterior. **Inicio** abre el menú del televisor.
- **Rendimiento**. En TV, las pantallas estáticas actualizan el progreso como máximo cinco veces por segundo. El mando, el vídeo y las letras animadas pueden solicitar imágenes antes.

## [Versión 8 · Aeri Android 8.0.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v8.0.0-android.16)

- **Bluetooth** — Aeri consulta la frecuencia de salida multimedia que comunica Android. Desde Android 13 también puede usar las frecuencias declaradas por la salida Bluetooth activa. Android sigue eligiendo el códec. Si la ruta no admite el formato solicitado, Aeri recurre a la configuración compatible del dispositivo.
- **Continuidad** — La salida predeterminada permite que Android ajuste el búfer si los datos llegan tarde. La reserva de audio pasa de 80 a 120 ms. Aeri atenúa los picos que saturarían la señal y suaviza la transición al silencio y el regreso del audio si se agota la reserva.
- **Actualizaciones** — En **Ajustes → Acerca de → Actualizaciones** puedes abrir la última publicación en GitHub. El aviso de nueva versión también enlaza a la publicación detectada. La descarga muestra el porcentaje y puede continuar desde el último tramo guardado si se interrumpe el Wi-Fi y el servidor acepta la reanudación.

## [Versión 7 · Aeri Android 7.0.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v7.0.0-android.15)

- **Batería** — Cuando la aplicación deja de tener una superficie visible, Aeri detiene el vídeo, la portada animada y el visualizador. El audio sigue en segundo plano y el vídeo continúa en el minirreproductor visible. Al pausar, la salida local se libera tras cinco segundos de inactividad.
- **Interfaz** — Si solo cambian el tiempo y la barra de progreso, Aeri ajusta la frecuencia de dibujo al ancho de la pantalla, la duración y la velocidad de reproducción. Los gestos y las animaciones pueden pedir un fotograma en cualquier momento.
- **Datos móviles** — Durante la reproducción, Aeri carga el audio por tramos cerca de la posición actual. Así puede evitar transferir partes que saltas. Se mantienen la calidad elegida, la reproducción con Wi-Fi, las descargas completas y el ajuste de ahorro de datos.

## [Versión 6 · Aeri Android 6.0.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v6.0.0-android.14)

- **Canciones y playlists** — Abre el menú de una canción y pulsa **Descargar**. En una playlist, toca la flecha de descarga para guardar la lista completa. Aeri solicita la mejor calidad original disponible para tu cuenta y la fuente. Consulta el progreso y las canciones guardadas en **Biblioteca → Descargas**.
- **Carpeta de destino** — En la primera descarga elige una carpeta en el selector de Android y pulsa **Usar esta carpeta**. Puedes cambiarla en **Ajustes → Descargas → Cambiar**. Las canciones ya guardadas conservan su ubicación. Con datos móviles, Aeri pide confirmación antes de descargar.
- **Buscador de playlists** — Aeri dibuja la consulta, el cursor y la selección dentro del campo mientras escribes. Android sigue gestionando el teclado y las acciones de copiar y pegar.
- **Reproducción** — Un hilo prepara una pequeña reserva de audio para reducir los cortes breves. La reproducción tiene prioridad sobre las descargas de música.

## [Versión 5 · Aeri Android 5.0.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v5.0.0-android.13)

- **Búsqueda en playlists** — Escribe partes del título, del artista o del álbum en cualquier orden. Por ejemplo, «feid cancion» encuentra «Canción» de Feid. El filtro incluye las listas de canciones guardadas y favoritas. El contador muestra los resultados de la lista actual y las sugerencias vuelven al borrar la consulta.
- **Ahorro de datos** — En Inicio, un círculo lleno indica «Activado» y uno vacío indica «Desactivado». Cambia la opción en **Ajustes → General → Red**. Aeri conserva tu preferencia y empieza con el ahorro desactivado en instalaciones nuevas.
- **Una sola cuenta** — En **Ajustes → Cuenta**, al iniciar sesión en Spotify o YouTube Music se cierra la sesión del otro servicio en Aeri. Si la nueva autenticación falla, conservas la anterior. Si antes tenías ambas conectadas, al actualizar se conserva YouTube Music por ser el servicio de reproducción.
- **Conexión y fluidez** — Si cambia la red durante una lectura de audio, Aeri puede volver a pedir el bloque pendiente en la nueva conexión. El buscador reutiliza los datos de la lista entre pulsaciones y Ajustes evita copiar la biblioteca de Spotify al dibujar la cuenta.

**Importación de Spotify.** Con YouTube Music conectado puedes importar listas mediante enlaces públicos desde **Conexiones**. Las transferencias privadas que requieren acceso simultáneo a los dos servicios quedan limitadas por el uso de una sola cuenta.

## [Versión 4 · Aeri Android 4.0.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v4.0.0-android.12)

- **Ahorro de datos.** Inicio muestra si está activado. En instalaciones nuevas empieza desactivado. Al actualizar se mantiene tu última elección. Puedes cambiarla en **Ajustes → Reproducción** sin responder preguntas al iniciar.
- **Descargas.** Se retiraron el apartado de música descargada, sus ajustes y las acciones de descarga manual y automática. Los archivos ya guardados se conservan. Las actualizaciones de la aplicación siguen disponibles por Wi-Fi.
- **Conexión.** Al pasar de Wi-Fi a datos móviles o viceversa, las nuevas solicitudes usan la nueva conexión. Ante fallos temporales al iniciar una pista, Aeri vuelve a intentarlo una vez si la canción y la cuenta siguen siendo las mismas.
- **Spotify.** Inicia o cierra sesión en **Ajustes → Cuenta → Spotify**. La importación y la sincronización de listas siguen en **Conexiones**.
- **Playlists.** La lupa también aparece en listas de menos de 12 canciones. Escribe para filtrar y toca el icono de copiar para guardar la consulta completa en el portapapeles. Mantén pulsado el texto para seleccionar solo una parte. Las acciones secundarias ocupan menos espacio.
- **Reproducción.** Si una canción no puede empezar, Aeri la deja seleccionada para que puedas reintentar con **Reproducir**. Si el decodificador se detiene al principio de una canción, el reproductor intenta recuperarla en vez de recorrer la cola.

## [Versión 3 · Aeri Android 3.0.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v3.0.0-android.11)

- **Playlists.** El filtro usa el editor de Android. Mantén pulsado el texto para seleccionar, copiar, cortar o pegar. El mismo campo acompaña el desplazamiento de la lista mientras escribes.
- **Ajustes.** El fondo, los colores y la navegación siguen el tema de Aeri. Las filas tienen más espacio táctil y las tablets conservan la distribución amplia.
- **Vídeo.** Aeri reutiliza la información de vídeo que ya recibió al preparar el audio y prioriza la reproducción por segmentos cuando la conexión lo requiere.
- **Ahorro de datos.** Al iniciar Aeri con conexión, elige **Activar** para escuchar música con letras y carátulas sin cargar vídeos, incluso por Wi-Fi. Elige **Seguir con vídeos** para mantener la reproducción habitual. Puedes cambiarlo en **Ajustes → Reproducción**.
- **Idiomas.** El idioma elegido se aplica al momento. Se completó el catálogo en español y se tradujeron los diálogos y mensajes específicos de Android a los 23 idiomas. Algunas cadenas heredadas de escritorio en otros idiomas aún aparecen en inglés.
- **Actualizaciones.** Desde la versión 3, Aeri programa una consulta a GitHub cada seis horas. Android puede retrasarla. Aeri solo descarga el APK e inicia la instalación con Wi-Fi validada. Comprueba el SHA-256, la versión, la compatibilidad y la firma. En Android 12 o posterior intenta completar la instalación automáticamente si tiene permiso y el sistema lo admite. En los demás casos aparece un aviso para que confirmes la instalación.

## [Versión 2 · Teclado en playlists](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v2.0.0-android.10)

- El filtro de cada playlist mantiene el foco al cambiar la distribución con el teclado abierto.
- La lista ajusta su posición cuando el campo queda cubierto o demasiado cerca del borde del teclado. Este ajuste se aplica sin acumular animaciones.
- La pulsación prolongada copia el texto seleccionado o la consulta completa. El teclado también puede seleccionar todo, copiar, cortar y pegar texto.

## [Versión 1 · Lanzamiento inicial](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v1.0.0-android.9)

- Interfaz táctil para teléfonos y tablets, con ajustes para la cámara, las barras de navegación, la orientación y el tamaño de pantalla.
- Inicio, búsqueda, biblioteca, playlists, letras, audio y vídeo de YouTube Music.
- Reproducción en segundo plano, controles de notificación, carátulas y ventana flotante.
- Descargas en carpetas privadas, ahorro de datos móviles y comprobación semanal de actualizaciones por Wi-Fi.
- APK para Android 9 o posterior en ARM64. Consulta la [guía de instalación](README.md#instalación) y el [alcance de la verificación](docs/VALIDACION.md).
