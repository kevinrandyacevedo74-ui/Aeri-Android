# Verificación de Aeri Android 2

El APK requiere Android 9 o posterior en ARM64. La API objetivo es 35. La comprobación se repite con `python3 android/verify.py version2.apk version1.apk`. El campo `versionCode` es un identificador interno independiente de la numeración pública.

| Área | Qué se comprueba |
| --- | --- |
| Interfaz, eventos y servicios de música | 31 pruebas de geometría y gestos con egui, estados de ventana, interpretación de respuestas de búsqueda y generación de la huella acústica a partir de señales sintéticas. |
| Cola y modelo | 72 pruebas del modelo de datos, reproducción, transición de pistas y orden aleatorio. |
| Vídeo | 3 pruebas de límites de cola y conversión de planos YUV. |
| Integración Java | Teclado simulado con composición, borrado, envío y cambio de editor. 17 casos de márgenes, además de carátula y sesión. Selección de diez iconos con un gestor de paquetes simulado para los niveles de API 28, 32, 33 y 35. |
| Red y actualizaciones | 229 comprobaciones Java de transporte, validación, consentimiento, carpetas, límites, versión, URL, SHA-256, compatibilidad y decisión de firma. Las dos pruebas de política de red en Rust forman parte de las 31 anteriores. |
| Empaquetado | Firma, alineación, manifiesto binario, iconos, permiso de audio, métodos DEX, JNI, bibliotecas ARM64 y segmentos de 16 KiB. |

La simulación distingue un indicador de gestos de una barra de botones y verifica los márgenes tras volver al modo original. Comprueba que las áreas táctiles de transporte y herramientas están dentro del área útil y separadas entre sí. La prueba de teléfono usa un área de 720 × 1600 con márgenes y varias densidades. Mide las etiquetas españolas de reproducción con Inter y comprueba que el gesto vertical sobre los filtros conserva la inercia. La prueba de reconocimiento genera una huella local con bloques de audio a 16 kHz. La prueba de búsqueda usa muestras de respuestas JSON.

Se simula la apertura del teclado y el envío de la consulta, incluso cuando el teclado confirma la última palabra y envía la búsqueda en el mismo fotograma. Se comprueba la separación de las cinco áreas táctiles de vídeo y la barra de progreso cuando hay espacio para ella en 42 combinaciones de ancho y alto. En una fila de 60 tarjetas, la optimización conserva la geometría y el siguiente identificador de la interfaz.

Las pruebas del filtro de playlist simulan un campo cubierto, uno próximo al teclado y uno con espacio suficiente. Se usan teléfono vertical y horizontal y tablet. Se comprueban el foco, la posición, los eventos de composición, la selección y la copia de texto Unicode, el pegado, la confirmación y el cambio de página. La simulación Java comprueba que se rechazan eventos de una conexión que ya perdió el foco. Los teclados físicos y de fabricantes deben validarse en dispositivos.

El verificador compara las firmas de ambos APK y comprueba el incremento del código interno. Los casos Java sobre compatibilidad simulan la decisión del gestor de paquetes. La instalación, la comprobación semanal y el consumo de datos deben probarse en Android.

Queda pendiente la [prueba en teléfonos y tablets](../android/README.md#validación-pendiente-en-dispositivo), incluidos el acceso real al micrófono, los resultados en línea, los lanzadores de cada fabricante y la transición del vídeo a la ventana flotante.
