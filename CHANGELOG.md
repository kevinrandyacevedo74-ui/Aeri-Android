# Versiones de Aeri Android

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
