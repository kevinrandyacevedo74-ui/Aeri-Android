# Verificación de Aeri Android 9

Ambas ediciones requieren Android 9 o posterior. El APK móvil usa ARM64 y el de TV admite ARMv7 y ARM64. La API objetivo es 35. La comprobación se repite con `python3 android/verify.py version9.apk version8.apk version7.apk version6.apk version5.apk version4.apk version3.apk version2.apk version1.apk`. El campo `versionCode` es un identificador interno independiente de la numeración pública.

| Área | Qué se comprueba |
| --- | --- |
| Interfaz, eventos y servicios de música | 59 pruebas de mando, escala de TV, limitación de picos, geometría y gestos con egui, estados de ventana, interpretación de respuestas de búsqueda, detección de fin prematuro, copia de consultas, reutilización de metadatos de vídeo y generación de la huella acústica a partir de señales sintéticas. |
| Cola y modelo | 72 pruebas del modelo de datos, reproducción, transición de pistas y orden aleatorio. |
| Vídeo | 3 pruebas de límites de cola y conversión de planos YUV. |
| Integración Java | Teclado simulado con composición, borrado, envío y cambio de editor. 17 casos de márgenes, además de carátula y sesión. Selección de diez iconos con un gestor de paquetes simulado para los niveles de API 28, 32, 33 y 35. |
| Red y actualizaciones | 465 comprobaciones Java de frecuencia de audio, reanudación de descargas, transporte, validación, consentimiento, carpetas, límites, versión, URL, SHA-256, compatibilidad y decisión de firma. Además se simula la conexión inicial sin red, la validación de Wi-Fi, el cambio a datos móviles y la persistencia de la preferencia de ahorro. |
| Idiomas | Correspondencia de 29 recursos nativos y 16 mensajes específicos en 23 idiomas. Presencia de las 1.899 claves en español y comprobación de sus variables. |
| Empaquetado | Firma, alineación, manifiesto binario, iconos, permiso de audio exclusivo de móviles y tablets, métodos DEX, JNI, bibliotecas ARM64 y, en TV, ARMv7. Los segmentos de Aeri se alinean a 16 KiB. El runtime C++ ARMv7 de NDK r27d usa páginas de 4 KiB. |

El verificador identifica la edición por su etiqueta, comprueba la lista exacta de arquitecturas, los símbolos de las bibliotecas y el archivo de actualización del DEX. El actualizador se prueba con listas de arquitecturas de sistemas de 32 y 64 bits, un sistema x86 y un archivo incompleto. Estas simulaciones no ejecutan el instalador del televisor.

En la versión 9.0.1 se verifica en cada biblioteca de TV que los dos shaders no contengan la comparación numérica de precisión de la línea 18. En el APK móvil se verifica que se conserva. El DEX de TV debe omitir el acceso al micrófono, el dictado y el almacenamiento de canciones. Una prueba con Mesa y OpenGL ES 3.2 compiló y enlazó los shaders de TV con GLSL ES 100 y 300, con y sin tramado. Esta prueba no reproduce el controlador del televisor.

Nueve pruebas de TV en Rust comprueban el inicio sin dimensiones válidas, los márgenes de un teclado que cubre la ventana y simulan superficies de 1280 × 720, 1920 × 1080 y 3840 × 2160 con cuatro densidades, la posición del puntero, el foco en una cuadrícula, la restauración al volver, la repetición del mando, el arrastre con OK, la edición, los controles ocultos en Ajustes y el desplazamiento por ambos ejes. El verificador lee el manifiesto del APK para comprobar el banner, el acceso de TV en cada variante del icono y que se pueda instalar sin pantalla táctil.

La simulación distingue un indicador de gestos de una barra de botones y verifica los márgenes tras volver al modo original. Comprueba que las áreas táctiles de transporte y herramientas están dentro del área útil y separadas entre sí. La prueba de teléfono usa un área de 720 × 1600 con márgenes y varias densidades. Mide las etiquetas españolas de reproducción con Inter y comprueba que el gesto vertical sobre los filtros conserva la inercia. La prueba de reconocimiento genera una huella local con bloques de audio a 16 kHz. La prueba de búsqueda usa muestras de respuestas JSON.

Se simula la apertura del teclado y el envío de la consulta, incluso cuando el teclado confirma la última palabra y envía la búsqueda en el mismo fotograma. Se comprueba la separación de las cinco áreas táctiles de vídeo y la barra de progreso cuando hay espacio para ella en 42 combinaciones de ancho y alto. En una fila de 60 tarjetas, la optimización conserva la geometría y el siguiente identificador de la interfaz.

Las pruebas del filtro de playlist simulan un campo cubierto, uno próximo al teclado y uno con espacio suficiente. Se usan teléfono vertical y horizontal y tablet. Se comprueban el foco, la posición, los eventos de composición, la selección y la copia de texto Unicode, el pegado, la confirmación y el cambio de página. La simulación Java comprueba que se rechazan eventos de una conexión que ya perdió el foco. Los teclados físicos y de fabricantes deben validarse en dispositivos.

El proveedor de documentos simulado comprueba el permiso de lectura y escritura, su persistencia, la cancelación, el cambio de carpeta y la limpieza de una escritura fallida. La prueba gráfica inspecciona el texto enviado a dibujar en tres anchos de campo. La prueba de audio utiliza muestras sintéticas a 44,1 y 48 kHz. Verifica que se conserva el orden estéreo mientras se consume la reserva, al agotarla y al reanudar la producción.

Cuatro pruebas comprueban los límites de precarga con datos móviles, la prioridad de cada lector al adelantar y retroceder, la reutilización de bloques durante una reproducción completa y los intervalos de dibujo con distintas velocidades y anchos de pantalla.

Se simulan salidas multimedia de 44,1 y 48 kHz, frecuencias no declaradas y formatos de voz. La prueba de reserva comprueba ambos canales antes y después de la interrupción, incluidas las rampas de 2 ms. Para el APK se comprueban respuestas completas y parciales, rangos incorrectos, pérdida de red, contenido incompleto, bytes sobrantes y archivos alterados.

El verificador compara la firma del APK con las de las versiones anteriores indicadas y comprueba el incremento del código interno. Los casos Java sobre compatibilidad simulan la decisión del gestor de paquetes. La instalación, la comprobación periódica y el consumo de datos deben probarse en Android.

Queda pendiente la [prueba en teléfonos y tablets](../android/README.md#validación-pendiente-en-dispositivo), incluidos el acceso real al micrófono, los resultados en línea, los lanzadores de cada fabricante y la transición del vídeo a la ventana flotante.


## Pantalla negra de TV en 9.0.2

El verificador comprueba el modo de teclado del manifiesto según la edición. La prueba del editor simula la apertura, el cierre y el regreso a Buscar. El editor oculto debe rechazar el foco y las entradas antiguas.

En Linux con Mesa y `libEGL.so.1`, esta prueba adicional usa el renderizador real de la edición para TV y una superficie sin ventana. En ES 2 simula un controlador que rechaza índices de 32 bits. Comprueba los píxeles de un primer dibujo y de una malla con más de 65.535 vértices. En ES 3 comprueba que se conserva el formato de índices habitual.

```bash
for version in 2.0 3.0; do
  MESA_GLES_VERSION_OVERRIDE="$version" LIBGL_ALWAYS_SOFTWARE=1 EGL_PLATFORM=surfaceless \
    cargo test --locked --manifest-path android/tests/layout/Cargo.toml --features egui_glow --test tv_gl -- --nocapture
done
```

## Pruebas manuales de la versión 9

- Enciende el televisor, abre Aeri y comprueba que aparece Inicio sin teclado. Selecciona Buscar con OK, escribe, cierra el teclado y vuelve a navegar. Repite después de pulsar Inicio en el mando y regresar a la aplicación.

- Comprueba el arranque en frío y el regreso desde Inicio en un Android TV que antes mostraba `P0001`. Comprueba también un Google TV, la búsqueda por texto, la ausencia de solicitudes de micrófono y la reproducción al volver de la suspensión.
- Instala el APK de TV en Android TV y Google TV con sistemas ARM de 32 y de 64 bits. Anota el resultado de `adb shell getprop ro.product.cpu.abilist` y comprueba que abre Aeri TV. Comprueba el banner en Aplicaciones y ábrelo con OK. Repite en HD, Full HD y 4K con el recorte de bordes activado y desactivado. Anota la resolución de la superficie que Android entrega a la aplicación.
- Recorre Inicio, una fila horizontal, Biblioteca, una playlist larga y los menús solo con el mando. Abre el buscador, escribe con el teclado del sistema, confirma y vuelve con Atrás. Comprueba que el marco no salte detrás de Ajustes y que una pulsación de OK produzca una sola acción.
- Prueba el audio, la cola, el avance, las letras y el vídeo. Pulsa Inicio y vuelve desde el menú del televisor. En un equipo de poca memoria, compara consumo y fluidez con la misma lista en reposo, al desplazarte y durante la reproducción de vídeo.

- Compara una misma pista autorizada por altavoz, A2DP y Bluetooth LE donde esté disponible. Alterna entre canciones, pausa, reanuda, cambia de salida y comprueba la sincronización del vídeo con y sin ecualizador.
- Abre la publicación desde Actualizaciones y desde el aviso. Con una versión posterior disponible, corta el Wi-Fi durante la descarga, vuelve a comprobarla y revisa el porcentaje. Prueba el regreso desde el permiso de instalación y la cancelación.

- Con el mismo teléfono, brillo, volumen, señal y estado de caché, compara las versiones 8 y 9. Repite una lista completa y otra con saltos frecuentes. Anota los bytes móviles por aplicación, el consumo de batería, la temperatura y los cortes de audio. Repite con Wi-Fi y cambia de red durante una pista.
- Bloquea la pantalla mientras ves vídeo, vuelve a la aplicación y comprueba el vídeo y el audio. Repite con PiP visible y con el visualizador. Pausa durante más de cinco segundos y reanuda desde la notificación. Comprueba también la salida Bluetooth y el cambio automático de canción.

- Con el filtro de una playlist junto al teclado, selecciona una palabra, desplázate y comprueba que puedes seguir escribiendo, copiar y pegar. Repite en horizontal, con teclado flotante y en tablet.
- Comprueba que en una instalación limpia el ahorro empieza apagado y que se respeta su estado al reiniciar, sin diálogo. Cambia el ahorro en Ajustes → General → Red y comprueba el indicador de Inicio en los dos estados y con ambos temas.
- Busca y copia en listas de 1, 11, 12 y 100 canciones. Comprueba «Me gusta», canciones guardadas y una lista que siga recibiendo páginas. Combina título, álbum y artista sin tildes, prueba una consulta sin resultados y bórrala. Cambia de lista y comprueba que no se conserva el filtro.
- Actualiza con ambas sesiones abiertas y comprueba que queda YouTube Music. Cancela el acceso a Spotify y verifica la sesión previa. Completa el acceso, reinicia y comprueba que solo queda Spotify. Repite en sentido inverso y prueba un enlace público en Conexiones.
- Descarga un archivo propio y una playlist autorizada. Cancela primero el selector, elige después una subcarpeta en Música y comprueba que los archivos están allí. Reinicia en modo avión, reproduce una canción, cambia de carpeta y prueba un archivo guardado antes de actualizar. Repite tras revocar el permiso.
- Comprueba la visibilidad de una consulta larga mientras escribes, desplazas el cursor y seleccionas texto en ambos temas.
- Escucha pistas completas por altavoz y Bluetooth durante otra descarga y con la pantalla apagada. Compara los cortes de audio con la versión 8 en las mismas condiciones.
- Desconecta la red antes de iniciar una canción. Comprueba que queda seleccionada, recupera la red y pulsa Reproducir. Cambia de canción durante el reintento para descartar respuestas antiguas. Verifica el avance normal al finalizar y repite con la pantalla bloqueada.
- Con ahorro, alterna entre Wi-Fi y datos móviles. Comprueba el audio y las letras y verifica que no se transfieran segmentos de vídeo. Desactívalo y compara el tiempo hasta el primer fotograma con la misma pista y red.
- Interrumpe el Wi-Fi durante una descarga de actualización y antes de instalar. Confirma que la descarga no sigue por datos móviles. Prueba la recuperación con y sin permiso para instalar, incluidas las versiones anteriores a Android 12.
