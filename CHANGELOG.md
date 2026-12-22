# Historial de Aeri Android

Las cuatro primeras entregas se reconstruyeron a partir de sus paquetes de código fuente. Para consultar el código de una versión, abre su enlace. Los cambios de organización y documentación se aplicaron después de importar la entrega 4.

## [0.5.0-android.9](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v0.5.0-android.9)

- En **Ajustes → Descargas → Carpeta de descargas → Cambiar**, elige la memoria interna o una unidad que Android permita usar. Escribe una ruta como `Favoritas/2026`. Los archivos anteriores se quedan donde estaban. Las carpetas pertenecen a Aeri y Android puede borrarlas si desinstalas la aplicación.
- En **Descargas**, elige **Mejor original** para guardar AAC u Opus de la mayor calidad compatible que ofrezca la fuente. Es el ajuste inicial de una instalación nueva. Al actualizar se conserva el formato anterior. Elegir MP3 explícitamente permite mantener la conversión.
- Con datos móviles se pide permiso para cada descarga o lote. Si cambia la conexión a datos durante una descarga sin autorización, vuelve a iniciarla para confirmarla. Por Wi-Fi se mantiene únicamente el aviso habitual de listas muy grandes.
- En **Ajustes → Reproducción**, el ahorro de datos móviles mantiene audio, letras y portadas estáticas. Al volver al Wi-Fi, reaparecen los controles de vídeo según la configuración anterior.
- Con el buscador vacío, el **micrófono** abre el dictado del sistema. El servicio de voz instalado puede procesar el audio en línea. Los **auriculares** conservan el reconocimiento de canciones del entorno. Con texto escrito, pulsa la lupa o Buscar en el teclado.
- Inicio y la pantalla bloqueada permiten seguir escuchando. Al retirar Aeri de Recientes, el servicio de reproducción detiene la sesión cuando Android le entrega el evento de cierre.
- **Ajustes → Acerca de → Actualizaciones** permite consultar GitHub. Android programa una consulta cada siete días con Wi-Fi e Internet. Aeri avisa de las versiones posteriores y solicita confirmación antes de descargar e instalar.

## [0.5.0-android.8](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v0.5.0-android.8)

- **Buscador.** El campo conserva el foco y la posición al abrir el teclado. Puedes enviar la consulta con **Buscar** en el teclado o tocando la lupa después de escribir.
- **Desplazamiento.** Las páginas mantienen la animación al levantar el dedo. Inicio evita calcular las tarjetas que quedan fuera de la vista y deja de evaluar las animaciones terminadas.
- **Vídeo.** Toca la imagen para mostrar los controles. Puedes pausar, cambiar de pista, desplazarte por la canción, abrir la ventana flotante o activar la pantalla completa. También puedes tocar dos veces la imagen fuera de los botones para entrar y salir de la pantalla completa.
- **Ventana flotante (PiP).** Aeri ajusta la imagen al cambiar de tamaño. En Android 12 o posterior, prueba a pellizcar la ventana o a tocarla dos veces. Android y el fabricante determinan qué gestos y tamaños están disponibles.

## [0.5.0-android.7](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v0.5.0-android.7)

- El margen superior respeta la altura real del reloj y la cámara. El fondo del reproductor llega hasta el borde superior.
- El margen inferior distingue el indicador de gestos de las zonas de botones y la barra de tareas. La barra de reproducción mantiene su color detrás del indicador al abrir una canción desde el tema claro.
- Los controles de reproducción y herramientas ocupan más ancho en teléfonos. Al girar, se colocan en la misma fila cuando disponen de espacio.
- Incluye los cambios de la prueba 6 y permite actualizar desde la 5 o la 6.

## 0.5.0-android.6 · Prueba local

- En teléfonos, las pestañas de reproducción se reparten el ancho. El título y el artista aprovechan el espacio a ambos lados de la portada. El selector de vídeo deja libre la cola.
- El desplazamiento vertical conserva la inercia sobre los carruseles. Inicio y los resultados de canciones solicitan más contenido al acercarse al final si el servicio ofrece otra página.
- La búsqueda combina respuestas de YouTube Music por identificador y admite más formatos de resultados.
- Reconocer canción puede escuchar música ambiental con el micrófono mientras la actividad está en primer plano.
- Ajustes oculta Atajos de teclado en Android. Cambiar el icono selecciona una de diez entradas de inicio del sistema.
- La ventana de imagen en imagen mantiene la relación de aspecto del vídeo y muestra la portada y el progreso en modo audio.

## [0.5.0-android.5](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/releases/tag/v0.5.0-android.5)

- Inicio, Explorar y Biblioteca se abren desde la barra inferior en ventanas estrechas. Las tablets mantienen el panel lateral cuando cabe.
- El reproductor compacto muestra la carátula, la canción y los controles principales. Más permite abrir el conjunto completo, incluso sin una canción cargada.
- Las filas de Inicio se recorren deslizando el dedo. Conservan las flechas cuando sirven para solicitar otra página. Las pestañas de Biblioteca se desplazan en una fila.
- El tamaño de títulos y portadas responde al ancho disponible. Los botones de artista pueden ocupar varias filas y los menús largos se desplazan.
- El paquete y el certificado de prueba son compatibles con la entrega 4. Se conservan el servicio de reproducción y los controles de la notificación.

## [0.5.0-android.4](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/tree/b649b6fbfd7f7a8c58d647251b3508bc6585f841)

- La cola continúa procesando eventos al minimizar Aeri y al apagar la pantalla.
- La notificación recibe saltos de pista, desplazamiento a una posición concreta y avance o retroceso de 10 segundos.
- La carátula y la posición siguen la última pista conocida, incluso si el servicio aún está arrancando.
- Inicio reutiliza el espacio de las secciones alejadas de la pantalla para reducir el trabajo durante el desplazamiento.

## [0.5.0-android.3](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/tree/0d1391aa95f0ff2888b08770d134f7c1039c7197)

- El buscador y el reproductor respetan el área útil de la ventana.
- Los filtros se recorren horizontalmente. El número de columnas se adapta a la anchura.
- La barra de reproducción deja libre la fila de información cuando la cola está vacía.
- Se incorporan pruebas de orientación, teclado y gestos táctiles.

## [0.5.0-android.2](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/tree/bb76eb796e8acfc4baaa32ed4f919a83e554e172)

- Lectura de márgenes de cámara, navegación del sistema y teclado.
- Mejora del tratamiento de carátulas en la notificación y la sesión multimedia.
- Compatibilidad con MediaCodec para vídeo H.264 y ajustes de memoria en cachés y fotogramas.

## [0.5.0-android.1](https://github.com/kevinrandyacevedo74-ui/Aeri-Android/tree/31ccb92e47d4ec7590d4163b0d11687b5d6beec7)

- Primera adaptación para ARM64 de [Aeri 0.5.0](https://github.com/grapedjuice/ytm-rs/tree/9029758d54691e3540fad7bff7286d135a4a01bb).
- Actividad nativa Android, integración JNI y empaquetado de la biblioteca de Rust.
- Distribución para teléfonos y tablets, controles táctiles y acceso a archivos mediante el selector del sistema.

Consulta la [guía de Android](android/README.md) para conocer los requisitos y las limitaciones de cada integración.
