# Privacidad en Android

Aeri Android usa el cliente de YouTube Music del proyecto de escritorio. La búsqueda, la reproducción y otras operaciones en línea transmiten solicitudes a los proveedores correspondientes. Las letras, traducciones, cuentas e integraciones opcionales pueden implicar servicios adicionales. Consulta el [inventario de servicios del proyecto original](PRIVACY.desktop.md) para conocer sus destinos y finalidades. La disponibilidad de cada integración depende de la plataforma.

## Datos en el dispositivo

- Las sesiones que guarda Aeri se cifran con una clave de [Android Keystore](android/java/app/aerimusic/android/Vault.java). El WebView usado en el inicio de sesión también mantiene cookies. Su almacén se comparte entre páginas abiertas por la aplicación.
- El historial, los ajustes y las descargas utilizan almacenamiento de la aplicación. Al borrar los datos o desinstalarla puedes perderlos. La copia de seguridad automática está deshabilitada en el manifiesto.
- El selector de Android permite elegir documentos para importar o exportar. Los documentos exportados a otra ubicación pueden conservarse después de desinstalar Aeri.
- La sesión multimedia comparte título, artista, carátula y posición con Android. Los ajustes de privacidad de la pantalla de bloqueo y el fabricante determinan cómo aparecen.

## Actualizaciones

Aeri consulta periódicamente la última publicación estable de este repositorio en GitHub mediante Wi-Fi. GitHub recibe la dirección IP y los datos de la solicitud web. El APK se guarda en la caché privada y se verifica antes de entregarlo al instalador de Android. La consulta de versiones no envía búsquedas, canciones ni credenciales de YouTube Music.

## Permisos declarados

| Permiso | Uso |
| --- | --- |
| INTERNET y ACCESS_NETWORK_STATE | Consultar el catálogo, obtener contenido y comprobar la conexión. |
| FOREGROUND_SERVICE y FOREGROUND_SERVICE_MEDIA_PLAYBACK | Mantener el servicio multimedia durante la reproducción. |
| RECORD_AUDIO | Reconocer música cuando el usuario lo solicita. |
| POST_NOTIFICATIONS | Mostrar avisos de actualización. |
| RECEIVE_BOOT_COMPLETED | Conservar la programación de comprobaciones tras reiniciar. |
| REQUEST_INSTALL_PACKAGES y UPDATE_PACKAGES_WITHOUT_USER_ACTION | Solicitar al sistema que actualice Aeri. Android decide si requiere confirmación. |
| WAKE_LOCK | Mantener la CPU activa durante la reproducción y la transición entre canciones. |

Consulta el [manifiesto](android/AndroidManifest.xml) y la [guía de seguridad](SECURITY.md). Evita publicar registros o capturas que revelen sesiones, nombres de cuenta o información personal.
