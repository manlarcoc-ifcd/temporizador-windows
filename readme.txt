TEMPORIZADOR DE AVISOS PARA WINDOWS
==================================

Aplicación local de recordatorios generales para Windows 10 y 11.
Muestra un mensaje cada cierto número de minutos, hasta que canceles
el temporizador o cierres la aplicación.

USO
---
1. Si ya tienes temporizador.exe, ábrelo con doble clic. No necesitas
   instalar Rust para usar el ejecutable. Si clonaste el repositorio,
   sigue primero las instrucciones de compilación de README.md.
2. Escribe un único número entero entre 1 y 100 000 en el campo de minutos.
3. Escribe el mensaje que quieres ver y pulsa Iniciar.

Por ejemplo, si escribes 5, el mensaje aparece a los 5, 10, 15 minutos, etc.
La línea Próximo aviso muestra cuánto falta en minutos y segundos.
El aviso aparece encima de las ventanas normales de Windows aunque el
temporizador esté minimizado. Windows puede impedir que se superponga
a la pantalla de bloqueo, al aviso del UAC o a algunas aplicaciones en
pantalla completa exclusiva.

Si Windows devuelve errores al mostrar un aviso, el programa lo reintenta.
Tras dos segundos de fallos aparece un mensaje en la ventana principal;
al mostrar el aviso correctamente vuelve la cuenta regresiva.

CAMBIAR O DETENER EL TEMPORIZADOR
--------------------------------
- Aplicar cambios: si cambias el intervalo, el nuevo intervalo completo
  empieza al pulsar el botón. Si solo cambias el mensaje, se mantiene
  el horario y los próximos avisos muestran el texto nuevo.
- Cerrar (en el aviso): oculta ese aviso y el temporizador sigue en marcha.
- Cancelar: detiene la repetición y cierra el aviso si está visible.

SUSPENSIÓN E HIBERNACIÓN
-----------------------
Requisito aprobado:
el tiempo con el equipo suspendido o hibernado debe contar. Al volver,
si venció el intervalo, debe mostrarse un único aviso y conservarse la
frecuencia original, sin acumular los avisos que no pudieron mostrarse.

Ejemplo: intervalo de cinco minutos; suspendes después de dos minutos
y vuelves veinte minutos después. Corresponde un aviso al reanudar y
el siguiente tres minutos después.

Se comprobaron dos suspensiones S3 reales en Windows 10 IoT Enterprise
LTSC de 64 bits, compilación 19044: antes de vencer el intervalo y después
de varios vencimientos. También funcionaron la edición y la cancelación
al volver. La hibernación sigue pendiente porque está desactivada en el
equipo probado; estos resultados no certifican otros modos o equipos.
La prueba de interfaz existente no ejecuta esos ensayos adicionales.

ALCANCE Y LÍMITES
----------------
- Cada instancia mantiene una sesión. Cancelar permite iniciar otra.
- Cerrar la aplicación termina la sesión. Al abrir de nuevo hay que
  introducir el intervalo y el mensaje; no se guardan ajustes ni historial.
- Los avisos requieren la aplicación abierta y el equipo activo.
- El mensaje queda visible en el escritorio; no es un canal privado.
- No incluye cuentas, sincronización ni servicios externos.
- No está destinado a usos críticos que exijan avisos puntuales garantizados.

COMPILACIÓN, PRUEBAS Y MANTENIMIENTO
---------------------------------
README.md contiene los requisitos, los comandos vigentes para compilar
y comprobar el programa, y los enlaces a la documentación técnica.
Si Windows impide actualizar un ejecutable abierto, ciérralo antes
de volver a ejecutar el procedimiento indicado allí.

La revisión ejecutó pruebas de interfaz, suspensión S3 y consumo en el
entorno Windows 10 indicado. Para Windows 11 se conserva el reporte de
pruebas del usuario. Los resultados, la incidencia de preparación del
ensayo prolongado y los escenarios pendientes están en task.md.

spec.md define los requisitos y conserva las decisiones y sus motivos.
AGENTS.md contiene las reglas para los agentes que mantengan el proyecto.
