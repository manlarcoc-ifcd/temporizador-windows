# Guía de trabajo

## Alcance

Este proyecto es un temporizador de escritorio para Windows escrito en Rust. Los requisitos están en `spec.md` y el plan de implementación en `task.md`.

No crear código fuente, instalar dependencias ni ejecutar comandos hasta que el usuario apruebe el plan.

## Criterios de diseño e implementación

- **MVC y responsabilidad única:** el modelo valida los datos y programa los avisos; el controlador interpreta las acciones y coordina al modelo y la vista; la vista presenta el resultado y traduce los eventos de Windows. Mantener una responsabilidad clara en cada módulo y evitar que las reglas del temporizador dependan de Win32.
- **TDD:** escribir primero una prueba para cada comportamiento nuevo de la lógica. Comprobar que falla por el motivo esperado, implementar lo mínimo para que pase y refactorizar con las pruebas en verde.
- **KISS:** elegir la solución más simple que resuelva el requisito. El modelo recibe el tiempo transcurrido para que sus pruebas no dependan del reloj real ni de una ventana.
- **DRY:** mantener una única fuente para las reglas y los límites del intervalo. Reutilizar la validación y la programación al iniciar o editar una sesión.
- **YAGNI:** implementar el alcance acordado en `spec.md`. Introducir funciones, dependencias o abstracciones cuando resuelvan una necesidad concreta.
- **Seguridad:** validar las entradas antes de cambiar el estado, tratar los errores que impidan cumplir una función y usar los mínimos permisos necesarios. Revisar los riesgos y las dependencias de forma proporcional al uso y la distribución del programa.
- **Escalabilidad:** comprobar que el coste en tiempo y memoria sea adecuado para el uso previsto. Mantener las responsabilidades separadas para poder ampliar el programa y medir el rendimiento cuando se necesite soportar un volumen mayor.
- **Legibilidad:** usar nombres descriptivos y comentarios de línea (`//`) en español junto a las operaciones relevantes, para explicar por qué se hacen y para qué sirven. Evitar comentarios que solo repitan la instrucción.
- **Verificación:** ejecutar las pruebas, el formato y Clippy tras la aprobación. Verificar el comportamiento visual en Windows e indicar qué comprobaciones no se hayan podido realizar.
