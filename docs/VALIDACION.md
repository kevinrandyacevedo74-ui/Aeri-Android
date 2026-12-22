# Verificación de la entrega 4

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
