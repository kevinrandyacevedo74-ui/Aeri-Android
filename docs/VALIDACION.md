# Verificación de Aeri Android 10.5.3

El APK requiere Android 9 o posterior en ARM64. La API objetivo es 35. La comprobación se repite con `python3 android/verify.py actual.apk anterior.apk`. El campo `versionCode` es un identificador interno independiente de la numeración pública.

| Área | Qué se comprueba |
| --- | --- |
| Interfaz, eventos y servicios de música | 60 pruebas de modo del sistema, limitación de picos, geometría y gestos con egui, estados de ventana, interpretación de respuestas de búsqueda, detección de fin prematuro, copia de consultas, reutilización de metadatos de vídeo y generación de la huella acústica a partir de señales sintéticas. |
| Cola y modelo | 96 pruebas de estabilidad, búsqueda, gestión de caché, recuperación de miniaturas, del modelo de datos, reproducción, transición de pistas y orden aleatorio. |
| Vídeo | 3 pruebas de límites de cola y conversión de planos YUV. |
| Integración Java | Teclado simulado con composición, borrado, envío y cambio de editor. 17 casos de márgenes, además de carátula y sesión. Selección y reapertura con dieciocho iconos con un gestor de paquetes simulado para los niveles de API 28, 32, 33 y 35. |
| Red y actualizaciones | 671 comprobaciones Java de frecuencia de audio, reanudación de descargas, transporte, validación, consentimiento, carpetas, límites, versión, URL, SHA-256, compatibilidad y decisión de firma. Además se simula la conexión inicial sin red, la validación de Wi-Fi, el cambio a datos móviles y la persistencia de la preferencia de ahorro. |
| Idiomas | Correspondencia de 37 recursos nativos y 20 mensajes específicos en 23 idiomas. Presencia de las 1.903 claves en español y comprobación de sus variables. |
| Empaquetado | Firma, alineación, manifiesto binario, iconos, permiso de audio, métodos DEX, JNI, bibliotecas ARM64 y segmentos de 16 KiB. |

La simulación distingue un indicador de gestos de una barra de botones y verifica los márgenes tras volver al modo original. Comprueba que las áreas táctiles de transporte y herramientas están dentro del área útil y separadas entre sí. La prueba de teléfono usa un área de 720 × 1600 con márgenes y varias densidades. Mide las etiquetas españolas de reproducción con Inter y comprueba que el gesto vertical sobre los filtros conserva la inercia. La prueba de reconocimiento genera una huella local con bloques de audio a 16 kHz. La prueba de búsqueda usa muestras de respuestas JSON.

Se simula la apertura del teclado y el envío de la consulta, incluso cuando el teclado confirma la última palabra y envía la búsqueda en el mismo fotograma. Se comprueba la separación de las cinco áreas táctiles de vídeo y la barra de progreso cuando hay espacio para ella en 42 combinaciones de ancho y alto. En una fila de 60 tarjetas, la optimización conserva la geometría y el siguiente identificador de la interfaz.

Las pruebas del filtro de playlist simulan un campo cubierto, uno próximo al teclado y uno con espacio suficiente. Se usan teléfono vertical y horizontal y tablet. Se comprueban el foco, la posición, los eventos de composición, la selección y la copia de texto Unicode, el pegado, la confirmación y el cambio de página. La simulación Java comprueba que se rechazan eventos de una conexión que ya perdió el foco. Los teclados físicos y de fabricantes deben validarse en dispositivos.

El proveedor de documentos simulado comprueba el permiso de lectura y escritura, su persistencia, la cancelación, el cambio de carpeta y la limpieza de una escritura fallida. La prueba gráfica inspecciona el texto enviado a dibujar en tres anchos de campo. La prueba de audio utiliza muestras sintéticas a 44,1 y 48 kHz. Verifica que se conserva el orden estéreo mientras se consume la reserva, al agotarla y al reanudar la producción.

Cuatro pruebas comprueban los límites de precarga con datos móviles, la prioridad de cada lector al adelantar y retroceder, la reutilización de bloques durante una reproducción completa y los intervalos de dibujo con distintas velocidades y anchos de pantalla.

Se simulan salidas multimedia de 44,1 y 48 kHz, frecuencias no declaradas y formatos de voz. La prueba de reserva comprueba ambos canales antes y después de la interrupción, incluidas las rampas de 2 ms. Para el APK se comprueban respuestas completas y parciales, rangos incorrectos, pérdida de red, contenido incompleto, bytes sobrantes y archivos alterados.

El verificador compara la firma del APK con las de las versiones móviles 8.0.0, 9.0.0, 10.2.0, 10.3.0, 10.3.1, 10.4.0, 10.5.0, 10.5.1 y 10.5.2 y comprueba el incremento del código interno. Los casos Java sobre compatibilidad simulan la decisión del gestor de paquetes. La instalación, la comprobación periódica y el consumo de datos deben probarse en Android.

Queda pendiente la [prueba en teléfonos y tablets](../android/README.md#validación-pendiente-en-dispositivo), incluidos el acceso real al micrófono, los resultados en línea, los lanzadores de cada fabricante y la transición del vídeo a la ventana flotante.


Las pruebas de [listas locales](../src/ui/offline_store.rs) cubren el guardado y la carga tras reiniciar, la lectura del formato anterior, los archivos dañados y la separación de cuentas y canales. Una prueba de [cola](../android/tests/layout/queue.rs) lee una lista con una pista repetida, empieza desde dos posiciones distintas y avanza hasta el final. También se verifica el acceso por el identificador habitual, el orden de la barra lateral y la exclusión de listas incompletas. Son pruebas con datos sintéticos.

## Teclado de la versión 10.5.3

La simulación Java ejercita el editor compartido con texto en composición, confirmación de palabras, teclas individuales, borrado, cambio de tamaño y envío mediante la acción del teclado, un salto de línea o la tecla Intro. Las pruebas Rust de la barra principal comprueban el texto y la selección UTF-16 en dos orientaciones de teléfono y en tablet. Verifican que el último cambio y el envío se consuman juntos, una sola vez, y que una sesión anterior no pueda reescribir la consulta.

Queda pendiente la [comprobación con teclados reales](../android/README.md#comprobación-del-teclado).

## Fluidez de la versión 10.5.2

Las pruebas de interfaz comparan el dibujo completo y el parcial de 60 columnas en varios tamaños de pantalla, alturas de fila y posiciones del desplazamiento. Comprueban el tamaño total, las coordenadas y los identificadores de las filas visibles. Las pruebas del modelo cubren la reutilización de un resumen de 10.000 pistas, su invalidación al editar, las duraciones desconocidas y los créditos de varios artistas.

En un teléfono y una tablet, desliza las canciones de Inicio en ambos sentidos y pulsa la primera y la última columna. Busca en una playlist larga, cambia el orden, elimina una fila y vuelve a abrir la lista. Comprueba también la duración y el estado de descarga sin conexión. Alterna entre canción y vídeo y verifica el título y el corazón. Para medir la fluidez, compara los tiempos de fotograma de ambas versiones con el mismo dispositivo, contenido y caché.

## Estabilidad de la versión 10.5.1

Ejecuta `cargo test --locked --manifest-path android/tests/layout/Cargo.toml --test queue`. Las [pruebas de carga](../android/tests/layout/stability.rs) usan 200 instancias independientes del controlador y 50 operaciones por instancia. Comprueban que las 10.000 operaciones terminen sin superar los límites de cada grupo. Otras pruebas simulan 10.000 consultas consecutivas, cancelación en curso, límites de tamaño, saturación y reanudación con el reloj virtual de Tokio. La [prueba de carátulas](../src/images/byte_cache.rs) simula 10.000 solicitudes y 10.000 fallos.

La simulación no mide la capacidad de YouTube Music o GitHub. En teléfonos y tablets se debe comprobar el rendimiento con música en curso, cambios de red, búsquedas consecutivas y desplazamientos largos. Comprueba también la actualización desde una red Wi-Fi compartida.

## Pruebas de la versión 10.5.0

- Las pruebas de búsqueda comparan título y artista en ambos órdenes, acentos, puntuación, versiones remix, empates, letras intercambiadas y resultados en varios alfabetos. Los casos de paginación comprueban las tarjetas de canción y la separación de los carruseles.
- En un dispositivo, busca un título con y sin el artista. Prueba una falta de ortografía y comprueba que, si el servicio ofrece una corrección, puedes pulsarla. Abre todas las canciones, desplázate hasta la página siguiente y comprueba que las primeras no cambian de sitio.
- Comprueba en **Ajustes → Icono de la app** los cuatro iconos de corcheas y verifica sus colores en el lanzador. Abre Aeri desde cada uno, reinicia el dispositivo y vuelve al icono anterior.
- Recorre rápidamente Inicio, abre y cierra una playlist grande y regresa a las primeras filas. Comprueba que cada carátula siga junto a su canción. Repite sin conexión con canciones descargadas antes de actualizar.
- Filtra, ordena, selecciona y añade varias filas a la cola. Cambia la búsqueda y borra el filtro. Verifica el orden de la cola y la selección en teléfono y tablet.
- Las pruebas automáticas de la caché cubren los recuentos al eliminar, reintentar y vaciar entradas, la expulsión por límite de memoria y las respuestas tardías para una dirección reutilizada.

## Actualizador de la versión 10.3.1

La [simulación del gestor de paquetes](../android/tests/update_package.py) emplea el APK compilado para probar la escritura, la comprobación del SHA-256 y el paso desde el área privada al archivo de instalación. Simula respuestas sin información de firma, certificados distintos, varios firmantes, paquete o versión incorrectos y un reintento tras un fallo de lectura. La comprobación de la firma real con el SDK de Android se realiza por separado.

En una tablet Huawei y en otro dispositivo Android, instala 10.5.2 sobre una versión anterior con la misma firma. Busca la versión 10.5.3 desde el actualizador integrado. Comprueba que al terminar la descarga se muestre la verificación y después la opción de instalar. Repite al interrumpir la red, vuelve a conectarte por Wi-Fi y pulsa **Reintentar**. Revisa la autorización del sistema sin desinstalar Aeri.

## Pruebas manuales de la versión 10.3

- En **Ajustes → Temas → Modo**, elige **Sistema** y cambia el modo de Android con Aeri abierta y en segundo plano. Comprueba las páginas y el contraste del reloj. Repite con **Claro** y **Oscuro** fijos.
- Actualiza con un icono alternativo activo. Mientras suena una canción, elige otro icono y comprueba que la cola siga avanzando. Vuelve al inicio, abre desde el nuevo icono, cierra la tarea y vuelve a entrar. Repite con el clásico. Comprueba que solo quede un acceso en el cajón de aplicaciones.
- Descarga dos pistas con portadas de colores distintos. Con el fondo y el acento derivados de la portada, compara cada pista con y sin conexión tras reiniciar. Alterna rápidamente entre las dos y comprueba que el fondo corresponde a la última selección. Prueba también una pista sin imagen.

## Pruebas de regresión

- En Huawei y en otro dispositivo, comprueba que la pantalla muestre versión y tamaño. Prueba la cancelación, la reanudación, la denegación del permiso y el retorno desde Ajustes. Confirma que al pasar a datos móviles se detiene la descarga. Comprueba tanto la confirmación por sesión como la entrega por URI en sistemas compatibles.
- Abre una playlist, pega una búsqueda con acentos y emoji, borra un fragmento y luego todo. Comprueba después de cada cambio el texto, el cursor y las filas visibles. Repite con otro teclado.
- Tras descargar una canción con imagen, borra solo la caché temporal de miniaturas, reinicia sin red y comprueba la carátula en la lista, el reproductor y la notificación. Repite con una pista anterior que incluya imagen y otra sin ella.

1. Descarga una lista autorizada con una canción repetida, una con letra sincronizada y otra con letra personalizada. Repite con una lista descargada canción por canción.
2. Activa el modo avión, desactiva el Wi-Fi, finaliza Aeri y vuelve a abrirla. En **Biblioteca → Listas de reproducción** abre la lista habitual, busca una canción y empieza desde ella. Repite desde la barra lateral en tablet y prueba el modo aleatorio. Comprueba el orden, las letras, la posición al adelantar, la reproducción con pantalla apagada y el avance por toda la cola.
3. Actualiza desde 10.0.0 con una lista ya guardada y ábrela sin conexión. Recupera la red durante la reproducción y verifica que la cola sigue en la misma posición. Comprueba el cambio de cuenta, una carpeta sin permiso, una canción ausente y la recuperación del permiso.
4. Verifica el guardado de una lista de más de cien pistas desde su tarjeta, la cancelación del aviso y el uso de las mismas pistas en varias listas.


- Compara una misma pista autorizada por altavoz, A2DP y Bluetooth LE donde esté disponible. Alterna entre canciones, pausa, reanuda, cambia de salida y comprueba la sincronización del vídeo con y sin ecualizador.
- Abre la publicación desde Actualizaciones y desde el aviso. Con una versión posterior disponible, corta el Wi-Fi durante la descarga, vuelve a comprobarla y revisa el porcentaje. Prueba el regreso desde el permiso de instalación y la cancelación.

- Con el mismo teléfono, brillo, volumen, señal y estado de caché, compara las versiones 10.5.1 y 10.5.2. Repite una lista completa y otra con saltos frecuentes. Anota los bytes móviles por aplicación, el consumo de batería, la temperatura y los cortes de audio. Repite con Wi-Fi y cambia de red durante una pista.
- Bloquea la pantalla mientras ves vídeo, vuelve a la aplicación y comprueba el vídeo y el audio. Repite con PiP visible y con el visualizador. Pausa durante más de cinco segundos y reanuda desde la notificación. Comprueba también la salida Bluetooth y el cambio automático de canción.

- Con el filtro de una playlist junto al teclado, selecciona una palabra, desplázate y comprueba que puedes seguir escribiendo, copiar y pegar. Repite en horizontal, con teclado flotante y en tablet.
- Comprueba que en una instalación limpia el ahorro empieza apagado y que se respeta su estado al reiniciar, sin diálogo. Cambia el ahorro en Ajustes → General → Red y comprueba el indicador de Inicio en los dos estados y con ambos temas.
- Busca y copia en listas de 1, 11, 12 y 100 canciones. Comprueba «Me gusta», canciones guardadas y una lista que siga recibiendo páginas. Combina título, álbum y artista sin tildes, prueba una consulta sin resultados y bórrala. Cambia de lista y comprueba que no se conserva el filtro.
- Actualiza con ambas sesiones abiertas y comprueba que queda YouTube Music. Cancela el acceso a Spotify y verifica la sesión previa. Completa el acceso, reinicia y comprueba que solo queda Spotify. Repite en sentido inverso y prueba un enlace público en Conexiones.
- Descarga un archivo propio y una playlist autorizada. Cancela primero el selector, elige después una subcarpeta en Música y comprueba que los archivos están allí. Reinicia en modo avión, reproduce una canción, cambia de carpeta y prueba un archivo guardado antes de actualizar. Repite tras revocar el permiso.
- Comprueba la visibilidad de una consulta larga mientras escribes, desplazas el cursor y seleccionas texto en ambos temas.
- Escucha pistas completas por altavoz y Bluetooth durante otra descarga y con la pantalla apagada. Compara los cortes de audio con la versión 7 en las mismas condiciones.
- Desconecta la red antes de iniciar una canción. Comprueba que queda seleccionada, recupera la red y pulsa Reproducir. Cambia de canción durante el reintento para descartar respuestas antiguas. Verifica el avance normal al finalizar y repite con la pantalla bloqueada.
- Con ahorro, alterna entre Wi-Fi y datos móviles. Comprueba el audio y las letras y verifica que no se transfieran segmentos de vídeo. Desactívalo y compara el tiempo hasta el primer fotograma con la misma pista y red.
- Interrumpe el Wi-Fi durante una descarga de actualización y antes de instalar. Confirma que la descarga no sigue por datos móviles. Prueba la recuperación con y sin permiso para instalar, incluidas las versiones anteriores a Android 12.
