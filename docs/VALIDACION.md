# Verificación de la entrega 9

La prueba se prepara para Android 9 o posterior en ARM64. La compilación utiliza la API objetivo 35. El verificador compara el paquete, el código de versión y el certificado con las entregas 5, 7 y 8 y la prueba 6. La verificación se puede repetir con `python3 android/verify.py nuevo.apk version5.apk version6.apk version7.apk version8.apk`.

| Área | Qué se comprueba |
| --- | --- |
| Interfaz, eventos y servicios de música | 29 pruebas de geometría y gestos con egui, estados de ventana, interpretación de respuestas de búsqueda y generación de la huella acústica a partir de señales sintéticas. |
| Cola y modelo | 72 pruebas del modelo de datos, reproducción, transición de pistas y orden aleatorio. |
| Vídeo | 3 pruebas de límites de cola y conversión de planos YUV. |
| Integración Java | Teclado simulado con composición, borrado, envío y cambio de editor. 17 casos de márgenes, además de carátula y sesión. Selección de diez iconos con un gestor de paquetes simulado para los niveles de API 28, 32, 33 y 35. |
| Red y actualizaciones | 229 comprobaciones Java de transporte, validación, consentimiento, carpetas, límites, versión, URL, SHA-256, compatibilidad y decisión de firma. Las dos pruebas de política de red en Rust forman parte de las 29 anteriores. |
| Empaquetado | Firma, alineación, manifiesto binario, iconos, permiso de audio, métodos DEX, JNI, bibliotecas ARM64 y segmentos de 16 KiB. |

La simulación distingue un indicador de gestos de una barra de botones y verifica los márgenes tras volver al modo original. Comprueba que las áreas táctiles de transporte y herramientas están dentro del área útil y separadas entre sí. La prueba de teléfono usa un área de 720 × 1600 con márgenes y varias densidades. Mide las etiquetas españolas de reproducción con Inter y comprueba que el gesto vertical sobre los filtros conserva la inercia. La prueba de reconocimiento genera una huella local con bloques de audio a 16 kHz. La prueba de búsqueda usa muestras de respuestas JSON.

Se simula la apertura del teclado y el envío de la consulta, incluso cuando el teclado confirma la última palabra y envía la búsqueda en el mismo fotograma. Se comprueba la separación de las cinco áreas táctiles de vídeo y la barra de progreso cuando hay espacio para ella en 42 combinaciones de ancho y alto. En una fila de 60 tarjetas, la optimización conserva la geometría y el siguiente identificador de la interfaz.

El verificador compara el certificado real del APK con los anteriores. La prueba Java de compatibilidad simula el resultado de la comparación de firmantes. La instalación mediante el sistema, el aviso semanal y la medición de bytes consumidos requieren un dispositivo. El APK de la entrega 9 coincide con el de la prueba local 9.

Queda pendiente la [prueba en teléfonos y tablets](../android/README.md#comprobaciones-específicas-de-la-actualización-9), incluidos el acceso real al micrófono, los resultados en línea, los lanzadores de cada fabricante y la transición del vídeo a la ventana flotante.

## Registro histórico de la entrega 4

El APK de prueba se compiló para ARM64, Android 9 o posterior, con API objetivo 35. La verificación local comparó el identificador y el certificado con el APK de la entrega 3. Ambos coincidieron y el código de versión aumentó de 3 a 4.

| Área | Resultado | Alcance |
| --- | --- | --- |
| Interfaz y eventos | 10 pruebas superadas | Tamaños, teclado, gestos, orientación, espera y recepción de eventos sin dibujar. |
| Modelo, cola y aleatorio | 72 pruebas superadas | Orden, avance, repetición, pistas ocultas y transición con la ventana suspendida en una simulación. |
| Vídeo | 3 pruebas superadas | Límites de cola, conversión YUV y rechazo de búferes inválidos. |
| Integración Java | Pruebas superadas | Nueve escenarios de márgenes, asignación de carátulas y cambios de estado de sesión. |
| APK | Comprobaciones superadas | Firma, alineación, manifiesto, métodos DEX, JNI, bibliotecas ARM64 y segmentos de 16 KiB. |

El [registro de la ejecución](verificacion-android-4.txt) identifica los archivos originales de la entrega. El ZIP generado automáticamente por GitHub incluye una estructura y metadatos distintos. Una compilación propia con una nueva firma también tendrá otra suma de comprobación.

## Repetir las pruebas

Desde la raíz, tras preparar el [entorno de Android](../android/README.md#compilar-y-verificar), ejecuta lo siguiente.

```bash
./android/build.sh
python3 android/verify.py
```

Para ejecutar solo las pruebas de la interfaz y la cola en un ordenador con Rust se puede usar el proyecto independiente de pruebas.

```bash
cargo test --locked --manifest-path android/tests/layout/Cargo.toml --target-dir target/layout -- --nocapture
```

## Qué queda por medir

La prueba de Inicio con 80 secciones mantuvo una altura de 21 236 puntos. Tras medir todas las secciones, recalculó 4 al situarse a mitad de la página. El resultado depende del tamaño simulado. Para evaluar la fluidez hay que medir tiempos de fotograma en el mismo dispositivo y con el mismo contenido.

Las pruebas automatizadas se ejecutaron sin dispositivo Android ni emulador. Quedan pendientes las [pruebas manuales](../android/README.md#comprobaciones-específicas-de-la-actualización-4) de notificación, bloqueo de pantalla, continuidad entre pistas, conectividad, inicio de sesión y rendimiento. La batería, las restricciones del fabricante y el códec elegido pueden afectar al resultado.
