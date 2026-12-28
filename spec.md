# Especificación: temporizador de avisos para Windows

## Iniciar una sesión

Antes de empezar, la aplicación hace dos preguntas: **¿Cada cuántos minutos quieres recibir un aviso?** y **¿Qué mensaje quieres que se muestre?**. El botón **Iniciar** valida las respuestas y empieza a contar desde cero.

- **Intervalo en minutos** acepta un solo número entero entre **1 y 100 000**, ambos incluidos. Admite espacios alrededor del número.
- **Mensaje** pide una frase que se utilizará en todos los avisos mientras no se cambie. Acepta texto con acentos y otros caracteres Unicode. Si el campo está vacío o solo contiene espacios, la aplicación explica el error.
- El primer aviso aparece al cumplirse el intervalo. Después se repite con la misma frecuencia hasta que se cancele el temporizador o se cierre la aplicación. Por ejemplo, con `5` aparecen avisos en los minutos 5, 10 y 15; con `11`, en los minutos 11, 22 y 33.
- Mientras está en marcha, la ventana principal indica el tiempo restante hasta el próximo aviso en minutos y segundos. Cambiar solo el mensaje conserva la cuenta; cambiar el intervalo la reinicia.
- Una entrada inválida muestra un mensaje en español y no inicia la sesión ni modifica la programación de una sesión que ya esté activa.

## Editar y cancelar

- Durante una sesión se pueden cambiar el intervalo, la frase o ambos y confirmar con **Aplicar cambios**. Editar los campos antes de confirmar no cambia los avisos.
- Si se confirma un intervalo distinto, la cuenta reinicia en ese momento: el siguiente aviso llega tras el nuevo intervalo completo.
- Cambiar la frase deja intactos los horarios y se aplica a los avisos siguientes.
- **Cancelar** detiene la repetición y cierra la ventana de aviso, si está visible. Cerrar la aplicación también detiene el temporizador.
- Después de cancelar se puede iniciar otra sesión con los valores que figuren en los campos.

## Mostrar los avisos

- Cada vez que vence el intervalo, se muestra la frase en una ventana que queda por encima de las ventanas normales del escritorio, aunque la aplicación principal esté minimizada. Si está minimizada, el aviso aparece sin pedir el foco; si no lo está, se intenta activar el aviso en primer plano cuando Windows lo permite.
- El aviso se puede cerrar sin detener la sesión y no bloquea la edición ni la cancelación. Si llega otro aviso mientras la ventana sigue abierta, se actualiza la misma ventana.
- Los avisos se calculan con tiempo transcurrido. Si la aplicación se retrasa y vence más de un intervalo, muestra un solo aviso al reanudarse; el siguiente mantiene la frecuencia prevista, sin acumular el retraso.
- Si Windows no acepta el mensaje o no permite mostrar la ventana, el aviso sigue pendiente y se reintenta al comprobar de nuevo el reloj. Que Windows no conceda el foco no cuenta como fallo si la ventana se mostró por encima de las ventanas normales.
- Si pasan dos segundos desde el primer intento fallido y el aviso aún está pendiente, la cuenta muestra un mensaje de reintento. El mensaje desaparece al mostrar el aviso correctamente, cancelar o confirmar un intervalo distinto.
- Windows no garantiza que una aplicación pueda ganar el foco o superponerse al escritorio seguro del UAC, a la pantalla de bloqueo ni a todas las aplicaciones en pantalla completa exclusiva. El objetivo verificable es que el aviso se sitúe por encima de las ventanas normales del escritorio sin depender de que el temporizador tenga el foco.
