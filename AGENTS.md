# Guía de trabajo

## Alcance

Este proyecto es un temporizador de escritorio para Windows escrito en Rust. Los requisitos están en `spec.md` y el plan de implementación en `task.md`.

No crear código fuente, instalar dependencias ni ejecutar comandos hasta que el usuario apruebe el plan.

## Criterios de diseño e implementación

### Arquitectura y SOLID

Elegir una arquitectura acorde con el problema. En este proyecto usamos **MVC**: el modelo valida los datos y programa los avisos; el controlador interpreta las acciones y coordina al modelo y la vista; la vista presenta el resultado y traduce los eventos de Windows.

- **S — Responsabilidad única:** dar a cada módulo una responsabilidad clara y una razón principal para cambiar.
- **O — Abierto/cerrado:** cuando se necesiten variantes, permitir añadirlas sin modificar repetidamente la lógica estable.
- **L — Sustitución de Liskov:** las implementaciones de un mismo contrato deben poder sustituirse sin romper lo que espera quien las usa.
- **I — Segregación de interfaces:** cada consumidor debe depender solo de las operaciones que necesita.
- **D — Inversión de dependencias:** mantener las reglas del negocio independientes de detalles como la interfaz gráfica, la persistencia o un servicio externo. El modelo del temporizador no depende de Win32 ni del reloj real: recibe el tiempo transcurrido.

### Simplicidad y mantenimiento

- **KISS:** elegir la solución más simple que cumpla el requisito y sea fácil de mantener.
- **DRY:** conservar una sola fuente para cada regla de negocio. Reutilizar código cuando representa la misma regla. En el temporizador, centralizar los límites del intervalo y compartir la validación y la programación al iniciar o editar una sesión.
- **YAGNI:** implementar lo que se necesita hoy, dentro del alcance acordado en `spec.md`. Añadir funciones, dependencias o abstracciones cuando resuelvan una necesidad concreta.
- **Legibilidad:** usar nombres descriptivos y comentarios de línea (`//`) en español para explicar el porqué y el propósito de las decisiones que el código no deja claras por sí solo.

### Pruebas, seguridad y escalabilidad

- **TDD:** escribir primero una prueba para cada comportamiento nuevo de la lógica. Confirmar que falla por el motivo esperado, implementar lo mínimo para que pase y refactorizar manteniendo las pruebas en verde.
- **Seguridad:** validar las entradas antes de cambiar el estado, tratar los errores que impidan cumplir una función y usar los mínimos permisos necesarios. Revisar los riesgos y las dependencias según el uso y la distribución del programa.
- **Escalabilidad:** definir la carga que debe soportar el sistema, medir el tiempo y la memoria bajo esa carga y optimizar cuando los resultados lo justifiquen.
- **Verificación:** ejecutar las pruebas y las comprobaciones de formato y Clippy tras la aprobación. Comprobar los flujos principales por sus puntos de entrada habituales. Cuando el cambio afecte a la interfaz, ejecutar `tests/interfaz_windows.ps1` en Windows. Indicar qué quedó sin verificar.

### Regla práctica

Si dos principios parecen entrar en conflicto, elegir la solución más sencilla que cumpla los requisitos actuales. Por ejemplo, usar una interfaz cuando haya una necesidad real de sustituir implementaciones.
