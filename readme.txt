TEMPORIZADOR DE AVISOS PARA WINDOWS
==================================

Aplicación de escritorio escrita en Rust. Muestra un mensaje cada cierto
número de minutos, hasta que canceles el temporizador o cierres la aplicación.

USO
---
1. Si ya tienes temporizador.exe, ábrelo con doble clic. No necesitas
   instalar Rust para usar el ejecutable. Si clonaste el repositorio,
   sigue primero las instrucciones de compilación de este manual.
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

COMPILAR DESDE EL CÓDIGO FUENTE
------------------------------
Necesitas Rust y Cargo configurados para compilar en Windows. Abre
PowerShell en la carpeta del proyecto y ejecuta:

    powershell.exe -NoProfile -File .\actualizar-ejecutable.ps1

El comando ejecuta las pruebas unitarias, compila en modo release y
actualiza el temporizador.exe de esta carpeta solo si ambas tareas pasan.
Si el ejecutable está abierto y Windows no permite reemplazarlo, ciérralo
y vuelve a ejecutar el comando. Para compilar y abrir solo la copia de Cargo:

    cargo build --release --locked
    .\target\release\temporizador.exe

Cargo genera el nuevo ejecutable en target\release. El temporizador.exe
que está en la raíz del proyecto no se reemplaza automáticamente.

PRUEBAS Y ESTRUCTURA DEL CÓDIGO
------------------------------
    cargo test --locked                  # Todas las pruebas unitarias (22 en Windows)
    cargo test --locked controlador::    # Pruebas del controlador (10)
    cargo test --locked interfaz::pruebas # Pruebas del reintento de la etiqueta (2)
    cargo fmt --check                    # Comprobar el formato
    cargo clippy --locked --all-targets  # Analizar el código

El proyecto sigue el patrón MVC (Modelo, Vista y Controlador):

- src\temporizador.rs: modelo. Valida los datos y programa los avisos.
- src\interfaz.rs: vista. Muestra las ventanas y los controles de Windows.
- src\controlador.rs: controlador. Procesa las acciones y le indica a la
  vista qué debe mostrar.

Las pruebas unitarias están junto al código que comprueban, en los
módulos pruebas. Simulan el paso del tiempo y la respuesta a fallos
de escritura, sin esperar minutos reales ni abrir ventanas.

Para comprobar la interfaz, compila primero el ejecutable de release y
ejecuta este comando desde una sesión de escritorio de Windows:

    powershell.exe -NoProfile -File .\tests\interfaz_windows.ps1

La prueba abre el temporizador y una ventana de referencia, espera un
minuto real y verifica la cuenta regresiva, la edición, el aviso por
encima de otra ventana con el temporizador minimizado, la cancelación
y el cierre. Si falla el aviso, el script distingue entre un adelanto,
una restauración de la ventana principal y un aviso que no apareció.
