# GRKU

Solo para RICOH GR III y GR III HDF con firmware 2.10.

GRKU es experimental y no tiene garantía. Si GRKU falla, la cámara puede bloquearse durante el arranque. Lee la [guía de recuperación](https://grku.app/en/recovery/) antes de instalarlo. Al instalar GRKU, aceptas las [condiciones de uso](https://grku.app/terms/).

## Instalación

Desde Chrome o Edge en un ordenador, [grku.app](https://grku.app/) puede escribir GRKU en la tarjeta con un lector de tarjetas. Esto sustituye al paso 2.

1. Apaga la cámara.
2. Copia el contenido de `SD_ROOT`, no la carpeta en sí, en la raíz de la tarjeta SD. La raíz de la tarjeta tendrá entonces la carpeta `SCRIPT`.
3. Inserta la tarjeta. Solo la primera vez en esta cámara: mantén pulsado MENU mientras enciendes la cámara y espera a que la cámara se apague sola. Si GRKU o GRKit se ejecutaron antes en esta cámara, los scripts SD ya están activados: omite este paso y no te preocupes si mantener pulsado MENU no hace nada.
4. Enciende la cámara con normalidad.

![SD_ROOT → TARJETA SD: SCRIPT, DEVELOP.MOD, 00078350.588](images/card.png)

El paso 3 activa los scripts SD de la cámara: la cámara muestra Mode Set Command y Complete, y después se apaga sola. Si los scripts SD ya están activados, omite el paso 3.

![La pantalla Mode Set Command muestra Script - Enable y Complete.](images/camera-menu.png)

![ADJ → GRKU](images/camera-adj.png)

Tras la instalación, puedes borrar `00078350.588` y `DEVELOP.MOD` de la raíz de la tarjeta.

## Uso

Unos segundos después de encender la cámara, la pantalla de disparo muestra **GRKU** en la parte superior: GRKU se ha cargado. El primer arranque tras una instalación o actualización tarda más, a menudo de 15 a 20 segundos y hasta cerca de un minuto: no apagues la cámara hasta que se muestre **GRKU**. Las fotos hechas antes de que GRKU se cargue no tienen los efectos de GRKU. En modo de disparo, pulsa la palanca ADJ y selecciona la sexta entrada, GRKU.

![La página de GRKU muestra la lista de módulos y el efecto actual.](images/grku-root.jpg)

Foto: [MIKI Yoshihito](https://www.flickr.com/photos/mujitra/53311001084/), [CC BY 2.0](https://creativecommons.org/licenses/by/2.0/).

- **Film Look:** resalta un efecto para previsualizarlo en Live View y pulsa OK para conservarlo. Pulsa Fn para ajustar el efecto. No cambia los ajustes de Image Control de la cámara.
- **Encuadre:** XPan, 2,35:1, 16:9 y otras proporciones. Recorta las fotos JPEG, y los archivos DNG siguen siendo 3:2. Pulsa Fn para usar el encuadre solo como ayuda de composición o para configurar una máscara.
- **Guías:** líneas solo en la pantalla, no en la foto.
- **Impresión de fecha:** la fecha en la esquina inferior derecha de las fotos. Pulsa Fn para elegir el estilo de la fecha y la tipografía.
- **Glow:** Bloom y Halation, solo en fotos JPEG y sin previsualización en Live View.
- **Fuga de luz:** viñeteado, polvo, una fuga de luz y arañazos, solo en fotos JPEG y sin previsualización en Live View. Pulsa Fn para ajustar la intensidad de cada efecto.
- **Difusión:** el resplandor de un filtro de difusión Black Pro-Mist, solo en fotos JPEG y sin previsualización en Live View. Pulsa Fn para añadir Black Mist, un velo sobre las sombras, o Streak, el destello horizontal de un objetivo anamórfico.
- **Grano:** grano de película en las fotos. Pulsa Fn para elegir el tamaño del grano.
- **Borde:** un borde blanco o negro sobre la foto, del 3% o el 6% de su anchura, solo en fotos JPEG.

Todos los ajustes están también en la sección **GRKU**, al final de la pestaña Ajustes de personalización (C) de MENU. Cada módulo tiene una fila. Allí puedes activar o desactivar el módulo, marcar los efectos, proporciones o estilos que ADJ muestra en **Opciones**, ponerlos en tu orden en **Orden** y fijar el orden de los módulos en **Orden de ADJ**. GRKU conserva tus ajustes al apagar la cámara.

Todas las funciones y todos los ajustes se explican paso a paso y con imágenes en el manual de GRKU: https://grku.app/en/docs/

## Actualización

En Chrome o Edge en un ordenador, [grku.app](https://grku.app/) puede actualizar la tarjeta en un lector de tarjetas. Esto sustituye los pasos 2 y 3.

1. Apaga la cámara.
2. Elimina la carpeta `SCRIPT` de la tarjeta.
3. Copia la carpeta `SCRIPT` de `SD_ROOT` del nuevo paquete a la raíz de la tarjeta SD.
4. Enciende la cámara normalmente. No necesitas mantener pulsado MENU.

GRKU conserva tus ajustes y efectos en la carpeta `GRKU`, por lo que la actualización los mantiene.

## Solución de problemas

### La cámara inicia una actualización de firmware al mantener pulsado MENU

La raíz de la tarjeta contiene un archivo de firmware. Apaga la cámara, borra cada archivo `.bin` de la raíz de la tarjeta y repite el paso 3 de la instalación.

### La cámara no muestra Mode Set Command

- Mantén pulsado MENU y luego enciende la cámara.
- Copia el contenido de `SD_ROOT` en la raíz de la tarjeta, no dentro de `DCIM` ni de otra carpeta.

### GRKU no aparece en ADJ

1. Espera unos segundos tras encender la cámara, hasta que la pantalla de disparo muestre **GRKU** en la parte superior.
2. Comprueba que la raíz de la tarjeta tiene la carpeta `SCRIPT`.
3. Si la tarjeta tiene `SCRIPT/GRKU/INSTALL.ERR`, abre el menú de la cámara y comprueba que el paquete es para la versión de firmware de tu cámara. Si lo es, envía un [informe de dispositivo](mailto:support@grku.app) con `INSTALL.ERR`, `GRKU/REPORT.TXT` y `GRKU/BOOT.TXT` si la tarjeta lo tiene.
4. GRKU solo funciona con el firmware oficial de Ricoh.

### GRKU deja de funcionar después de formatear la tarjeta

Al formatear se borran GRKU y sus ajustes. Antes de formatear la tarjeta, copia la carpeta `GRKU` a un ordenador. Después de formatear, copia de nuevo el contenido de `SD_ROOT` y luego devuelve la carpeta `GRKU` a la raíz de la tarjeta.

## Eliminar GRKU

Desde Chrome o Edge en un ordenador, [grku.app](https://grku.app/) puede eliminar GRKU de la tarjeta con un lector de tarjetas, y también puede desactivar los scripts SD.

Apaga la cámara y borra las carpetas `SCRIPT` y `GRKU` de la tarjeta.

El ajuste de scripts SD sigue activado. Para desactivarlo:

1. En https://grku.app, descarga los archivos que desactivan los scripts SD de tu cámara.
2. Copia el contenido de `SD_ROOT` en la raíz de la tarjeta SD.
3. Inserta la tarjeta. Mantén pulsado MENU mientras enciendes la cámara. Espera a que la cámara se apague sola.
4. Borra `00078350.588` y `DEVELOP.MOD` de la raíz de la tarjeta.

Si la cámara se bloquea durante el arranque, consulta la [guía de recuperación](https://grku.app/en/recovery/).

GRKU no está afiliado a Ricoh.

Foto en las pantallas de la cámara: Mobnoboka, CC BY-SA 4.0.
