# Versiones de Aeri Android

## [Aeri Android 10.5.3](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.5.3-android.29)

- **Teclado del buscador principal.** La barra usa el editor de Android para escribir, corregir, seleccionar y borrar texto. Al pulsar **Buscar**, Aeri recibe la consulta completa, incluida la última palabra que acaba de confirmar el teclado.
- **Cambio de buscador.** Al limpiar la barra o pasar al filtro de una playlist, Aeri descarta las pulsaciones pendientes del campo anterior. El dictado y el reconocimiento de canciones conservan sus controles.

## [Aeri Android 10.5.2](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.5.2-android.28)

- **Inicio y Explorar.** Al deslizar una fila de canciones, Aeri prepara las columnas visibles y las que están a punto de entrar en pantalla. Mantiene el espacio de las demás para que el desplazamiento sea continuo.
- **Playlists largas.** Aeri reutiliza los cálculos de duración y los resultados de búsqueda mientras la lista y los filtros sigan iguales. Si editas la lista o llegan más canciones, actualiza esos datos.
- **Reproductor.** La barra evita copiar de nuevo los datos de la pista en cada fotograma. También se reduce el trabajo al mostrar los nombres de los artistas.

## [Aeri Android 10.5.1](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.5.1-android.27)

- **Búsqueda.** Al enviar otra consulta, Aeri cancela el trabajo pendiente de la anterior. Las sugerencias se gestionan por separado.
- **Redes con mucha actividad.** El catálogo limita las peticiones simultáneas por dispositivo. Si el servicio indica que está saturado, Aeri espacia los reintentos. El audio y el inicio de sesión quedan fuera de estas colas.
- **Carátulas.** Al desplazarte rápido, Aeri limita las miniaturas en espera, reserva espacio para las portadas locales y elimina los errores antiguos de la caché.
- **Actualizaciones por Wi-Fi.** Si ya tienes la versión actual, la comprobación automática puede terminar con una sola consulta de cabeceras a GitHub. Al actualizar, Aeri sigue comprobando el tamaño, la suma SHA-256, el paquete y la firma.

## [Aeri Android 10.5.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.5.0-android.26)

- **Búsqueda de canciones.** Las coincidencias exactas de título y artista suben en la lista. Prueba a escribir «Corazón Maluma» o «maluma corazon». Aeri también reconoce palabras incompletas y algunos errores de una letra en los resultados que devuelve YouTube Music.
- **Más resultados visibles.** Aeri reconoce canciones que llegan como tarjetas y muestra la sugerencia de ortografía incluso si no hay resultados. Al cargar más canciones se conserva el orden de las filas que ya ves.
- **Iconos.** Las notas ahora son dos corcheas unidas. En **Ajustes → Icono de la app** puedes elegir **Rojo sobre blanco**, **Rojo sobre negro**, **Blanco sobre rojo** o **Negro sobre rojo**. Si ya tenías uno de los dos primeros, se conserva tu combinación de colores.

## [Aeri Android 10.4.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.4.0-android.25)

- **Inicio y carátulas.** La caché mantiene el recuento de memoria y de imágenes pendientes. Al desplazarte, Aeri reutiliza memoria para buscar las miniaturas y descarta respuestas que ya no corresponden a la imagen solicitada.
- **Playlists.** La búsqueda y la selección comparten el orden de las filas. Al seleccionar varias canciones, Aeri solo copia sus datos cuando una acción los necesita.
- **Música sin conexión.** Aeri usa el índice de descargas para encontrar la portada de un vídeo cuya versión de audio está guardada. Se conservan las rutas de las carátulas anteriores.
- **Iconos.** En **Ajustes → Icono de la app**, elige **Nota en blanco** o **Nota en negro**. Las dos opciones muestran una nota musical roja. Se mantienen los catorce iconos anteriores.

## [Aeri Android 10.3.1](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.3.1-android.24)

- Aeri termina de escribir y cerrar el APK antes de indicar que la descarga terminó. Después muestra la verificación como una etapa separada.
- Si Android omite el certificado en la primera consulta, Aeri utiliza otra consulta del sistema. Una firma diferente sigue bloqueando la instalación.
- El APK completo se conserva fuera de la caché temporal. Si falla la lectura del certificado, se puede reintentar sin volver a descargarlo. Aeri vuelve a comprobar su tamaño y SHA-256.
- Los mensajes distinguen los problemas de almacenamiento, archivo dañado, lectura del certificado, firma y compatibilidad.

Si una versión anterior falla al llegar al 100 %, descarga el APK de esta publicación por Wi-Fi y pulsa **Actualizar** en Android. Conserva la instalación existente para mantener tus datos. La corrección se aplica a las siguientes actualizaciones desde Aeri.

## [Aeri Android 10.3.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.3.0-android.23)

- **Tema del dispositivo.** Elige **Ajustes → Temas → Modo → Sistema**. Aeri lee el modo claro u oscuro al iniciarse, al volver a la aplicación y cuando Android cambia de tema. Las opciones **Claro** y **Oscuro** siguen disponibles.
- **Cambio de icono.** El acceso de la pantalla de inicio se gestiona por separado del reproductor. Al abrir Aeri se comprueba qué icono está activo en Android.
- **Colores sin conexión.** Las canciones descargadas usan la misma carátula local para calcular el fondo y el acento con y sin conexión. Si falta la portada de una descarga anterior, Aeri intenta recuperarla del archivo de audio o de las miniaturas guardadas.
- **Cuatro iconos nuevos.** Aurora, Orbit, Pulse y Prisma se suman a las diez opciones anteriores en **Ajustes → Icono de la app**.

## [Aeri Android 10.2.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.2.0-android.22)

- **Carátulas sin conexión.** Aeri guarda la imagen disponible con los datos privados de cada descarga y la usa también en el reproductor y en la notificación. Para descargas anteriores, intenta recuperar la carátula incrustada al reproducir. Si falta, reproduce la pista una vez con conexión para que Aeri pueda guardar la imagen disponible.
- **Actualizaciones en Huawei y otros dispositivos Android.** En **Ajustes → Acerca de → Actualizaciones → Comprobar ahora**, revisa la versión y el tamaño. Pulsa **Descargar** para ver el progreso. Cuando Aeri termine de verificar el APK, pulsa **Instalar actualización** y confirma en Android. Si el sistema lo solicita, autoriza la instalación desde Aeri. Se requiere Wi-Fi.
- **Buscador de playlists.** El texto, el cursor y los resultados se actualizan juntos al escribir, pegar, borrar una selección o vaciar el campo.

## [Aeri Android 10.1.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.1.0-android.21)

- Reproducción sin conexión desde la playlist habitual y sus accesos directos, con búsqueda local, selección de pista, orden aleatorio y cola.
- Reutilización de las playlists guardadas en 10.0.0 y de las copias locales de audio de los vídeos. Se conservan las letras disponibles.
- Recuperación de la biblioteca al volver a tener conexión sin reiniciar la reproducción.

## [Versión 10 · Aeri Android 10.0.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v10.0.0-android.20)

- La aplicación se mantiene exclusivamente para teléfonos y tablets ARM64.
- Las playlists completas aparecen en **Biblioteca → Descargas** con su orden, repeticiones y letras disponibles. Se incluyen las listas abiertas con todas las canciones descargadas por separado.
- Aeri reutiliza los archivos locales y las letras guardadas, evita precargas redundantes y realiza el mantenimiento de carátulas en segundo plano.

## Versiones móviles 9

- [9.0.2](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v9.0.2-android.19), [9.0.1](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v9.0.1-android.18) y [9.0.0](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v9.0.0-android.17) conservan sus instaladores ARM64 y sumas de verificación.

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
