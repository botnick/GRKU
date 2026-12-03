# Herramienta de volcado del firmware

La herramienta de volcado del firmware copia en la tarjeta SD la imagen del firmware que ejecuta la cámara desde la memoria. El desarrollador usa esta imagen para dar soporte a una versión de firmware que GRKU aún no conoce.

Solo la necesitas si GRKU no es compatible con la versión de firmware de tu cámara o si el desarrollador te pide un volcado en un issue. Si GRKU ya funciona en tu cámara, no la necesitas.

La herramienta solo lee la memoria. No modifica la cámara, el firmware ni los ajustes de la cámara. Los archivos contienen solo firmware de Ricoh. No contienen fotos ni datos personales.

Para RICOH GR III, GR IIIx, GR IV, GR IV Monochrome y sus modelos HDF. Un único ZIP sirve para todas estas cámaras.

## Antes de empezar

- Los scripts SD deben estar activados. La instalación de GRKU los activa. Si nunca instalaste GRKU, instálalo una vez siguiendo primero los pasos 1 a 3 de la guía de instalación de tu cámara ([GR III y GR IIIx](https://grku.app/guides/gr3/en.pdf), [GR IV](https://grku.app/guides/gr4/en.pdf)).
- Mientras la herramienta está en la tarjeta, GRKU no se carga.
- Usa una batería cargada.
- Anota la versión del firmware que aparece en el menú de la cámara. La necesitas para el informe.

## Obtener la herramienta

Descarga [GRKU-dump.zip](https://grku.app/downloads/GRKU-dump.zip). Es el mismo archivo que `GRKU-<version>-dump.zip` en la [última versión publicada](https://grku.app/en/#news).

El ZIP contiene `SD_ROOT/SCRIPT/STARTUP.TTL`, `SD_ROOT/SCRIPT/GRDUMP/DUMP.SH`, `SD_ROOT/SCRIPT/GRDUMP/DUMP.BIN` y un `README.txt`.

## Volcar el firmware

1. Apaga la cámara. Quita la tarjeta y ponla en un ordenador.
2. Si la tarjeta tiene una carpeta `SCRIPT`, cópiala a tu ordenador como copia de seguridad. Si no tiene ninguna, omite este paso.
3. Descomprime la herramienta. Copia la carpeta `SCRIPT` del interior de `SD_ROOT` en la raíz de la tarjeta. Si el ordenador te lo pide, sustituye `SCRIPT/STARTUP.TTL`.
4. Expulsa la tarjeta de forma segura. Insértala en la cámara. Enciende la cámara con normalidad. No mantengas pulsado MENU.
5. Espera 2 minutos con la cámara encendida. Después apaga la cámara.
6. Pon la tarjeta en el ordenador y abre `SCRIPT/GRDUMP` en la tarjeta.

Si la carpeta tiene `DUMP.OK`, el volcado está completo. La carpeta también tiene `RTOS.BIN`, de unos 20 MB, e `INFO.TXT`.

Si la carpeta tiene `DUMP.ERR`, el volcado ha fallado. `DUMP.ERR` contiene el código de error. Envía la carpeta de todos modos.

Si la carpeta no tiene ninguno de los dos archivos, la cámara no ejecutó la herramienta. Comprueba que los scripts SD están activados. Después repite los pasos 4 a 6.

## Enviar los archivos

1. Comprime la carpeta `SCRIPT/GRDUMP` en un ZIP.
2. Envía el ZIP por correo electrónico a [support@grku.app](mailto:support@grku.app). Indica el modelo de la cámara y la versión del firmware.

Si el desarrollador te pidió el volcado, responde a ese correo con el ZIP adjunto. El ZIP ocupa unos 20 MB; si tu servicio de correo no admite un archivo de ese tamaño, envía en su lugar un enlace al archivo desde un servicio de intercambio de archivos.

## Restaurar la tarjeta

1. Borra la carpeta `SCRIPT` de la tarjeta.
2. Si hiciste una copia de seguridad en el paso 2, copia en la tarjeta la carpeta `SCRIPT` de tu copia de seguridad.

Con la copia de seguridad restaurada, GRKU se vuelve a cargar en el siguiente arranque. Sin copia de seguridad, la tarjeta queda como estaba antes: instala GRKU desde https://grku.app cuando dé soporte a tu firmware.
