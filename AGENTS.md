# Guía de trabajo

## Contexto y autorización

Temporizador local para Windows 10 y 11, escrito en Rust (edición 2024) con Win32 mediante `windows-sys`. Nivel 2 de baja complejidad técnica. El alcance y las decisiones canónicas están en [spec.md](spec.md); las tareas y evidencias, en [task.md](task.md).

- Antes de crear o modificar archivos, presenta alcance, contenido, rutas exactas y verificación; espera aprobación explícita.
- No crear código fuente, instalar dependencias ni ejecutar comandos hasta que el usuario apruebe el plan. La instalación o modificación del entorno necesita autorización específica.
- Trabaja únicamente sobre los archivos y objetivos aprobados. Un plan documental no autoriza cambios de código ni del ejecutable entregado; los checks aprobados pueden generar sus artefactos normales.
- Inspecciona el estado del repositorio antes de editar. Conserva cambios ajenos, convenciones e historial; ante un conflicto, detén los cambios afectados y consulta.
- Si aparecen archivos necesarios fuera del plan, cambios de alcance, arquitectura, dependencias o plataformas, presenta una propuesta revisada.
- Ayuda a resolver decisiones desconocidas con alternativas comprensibles y una recomendación; registra las pendientes sin convertirlas en requisitos.

## Autoridad y trazabilidad

Dentro de las instrucciones superiores del agente, rige la jerarquía documental de `spec.md`: alcance aprobado; requisitos; decisiones arquitectónicas aceptadas; diseño; tareas; reglas del agente; guías de entrada y uso.

- `spec.md` contiene requisitos, diseño breve y el registro canónico de recomendaciones, arquitectura y principios.
- `task.md` concreta trabajo, criterios de terminación y resultados. El código y los tests acreditan implementación, no sustituyen requisitos aprobados.
- `README.md` concentra preparación y comandos vigentes; `readme.txt` sirve al usuario del ejecutable.
- Si dos documentos aprobados se contradicen, identifica el conflicto y pide aclaración. No elijas una interpretación arbitraria.
- Consulta el registro antes de proponer otra solución. Conserva decisiones anteriores, alternativas, motivos, estados y condiciones de revisión.
- Un cambio de comportamiento actualiza requisitos, implementación, pruebas y documentación afectada dentro del mismo alcance autorizado.
- Un cambio arquitectónico actualiza el registro; crea un ADR solo si su impacto lo justifica y se aprueba el archivo.

## Arquitectura y principios

MVC: `interfaz` depende de `controlador`, y este de `temporizador`. `main` inicia la aplicación. La vista integra Win32 y el reloj; el modelo recibe tiempo transcurrido.

- **SOLID-S:** modelo para reglas y programación; controlador para acciones; vista para eventos y presentación.
- **SOLID-O:** incorporar puntos de extensión solo ante variantes reales; no anticipar interfaces.
- **SOLID-L:** actualmente no hay implementaciones propias intercambiables; si aparecen, exigir que respeten el mismo contrato.
- **SOLID-I:** mantener pequeños los contratos entre módulos, sin añadir traits por obligación.
- **SOLID-D:** mantener modelo y controlador independientes de Win32 y del reloj real; recibir el tiempo facilita pruebas.
- **KISS:** solución más sencilla que cumpla los requisitos, sin omitir corrección ni controles necesarios.
- **DRY:** una fuente para límites y reglas compartidas; reutilizar validación y programación al iniciar o editar.
- **YAGNI:** funcionalidades, capas y dependencias solo para necesidades aprobadas.
- **SoC:** separar responsabilidades útiles, sin añadir servicios o repositorios vacíos.
- **Legibilidad:** nombres explícitos, flujo comprensible y comentarios con contexto.

Las justificaciones, alternativas y exclusiones individuales están en el registro de `spec.md`. Prioridad ante conflictos: requisitos y seguridad aprobados, integridad de datos, corrección, simplicidad, mantenibilidad y extensibilidad futura.

## Desarrollo y documentación

- Usar SDD para invariantes, tiempo, estados y contratos sensibles; ODD para cambios pequeños y reversibles. La proporción orientativa 30/70 no es una cuota.
- Redactar documentación y comentarios en español; explicar acrónimos y mantener nombres coherentes.
- Usar `//` para explicar por qué o para qué existe una decisión, restricción o caso límite.
- Usar `//!` y `///` cuando aporten valor a módulos y contratos relevantes: propósito, errores, efectos, precondiciones e invariantes.
- Explicar especialmente contratos Win32 no evidentes: validez de identificadores, búferes y eventos durante una llamada.
- No comentar cada línea ni documentar exhaustivamente funciones triviales. Corregir comentarios obsoletos cuando cambie el comportamiento.
- Mantener README, manual y tareas coherentes con la SPEC, enlazando fuentes canónicas en vez de copiar su contenido completo.
- No dar por terminada una tarea que deje documentación relevante obsoleta. No editar documentos no afectados.

## Pruebas, seguridad y rendimiento

- TDD para cada comportamiento nuevo de la lógica y correcciones: prueba fallida por el motivo esperado, implementación mínima, pruebas satisfactorias, refactorización y comprobaciones adicionales.
- Usar tiempo simulado para lógica y controlador; pruebas por los puntos de entrada habituales para integración e interfaz.
- Validar todas las entradas antes de mutar la sesión y comprobar acciones contra el estado actual. No confiar solo en botones deshabilitados.
- Ejecutar con permisos de usuario normal; tratar los fallos relevantes de Win32 y justificar dependencias y actualizaciones.
- Actualmente no hay BD, red, cuentas ni secretos de servicios. El texto del aviso es visible en el escritorio.
- Incorporar persistencia requiere otro plan. La UI nunca accederá directamente a la BD: aplicación → CRUD/repositorio → BD, con restricciones y pruebas en su capa responsable.
- Carga actual: una sesión por instancia. Medir retraso del aviso, CPU y memoria antes de fijar objetivos u optimizar; no inventar límites.
- RF-17 tiene dos casos reales de suspensión S3 verificados en Windows 10; hibernación y Windows 11 siguen pendientes según `task.md`. Los tests con `Duration` no prueban la suspensión real.

## Verificación y cierre

Después de la aprobación, ejecutar las comprobaciones pertinentes con herramientas existentes. Para verificar sin descargas ni cambios en el lockfile:

```powershell
cargo test --locked --offline
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
```

Si falta una herramienta o dependencia, informar del bloqueo; no instalarla sin autorización. Si el cambio afecta a la interfaz, compilar el binario correspondiente dentro del plan y ejecutar desde un escritorio de Windows:

```powershell
powershell.exe -NoProfile -File .\tests\interfaz_windows.ps1
```

- Esta prueba necesita `target\release\temporizador.exe`; no verifica suspensión/hibernación ni la identidad del ejecutable de la raíz.
- Para documentación, revisar enlaces, coherencia, registro completo, diferencias y archivos afectados. Mantener este archivo en un máximo de 150 líneas.
- Declarar por separado comprobaciones satisfactorias, fallidas, no ejecutadas y bloqueadas. Registrar entorno y pendientes en `task.md`.
- Nunca atribuir una prueba de una capa a otra ni afirmar que un test pasó por haber leído su código.
- La trazabilidad y la calidad documental forman parte de los checks. Usar estados basados en evidencia.

Control de cumplimiento (Checks)
- Al final de cada respuesta que proponga un plan o toque archivos,
  incluye esta línea:
  Check: Alcance [OK/pendiente] | TDD [OK/N/A] | Capas BD [OK/N/A] | Verificación [hecha/pendiente]
- Si el usuario indica que faltan los checks o pide revisar
  AGENTS.md:
  1. Relee este archivo completo antes de continuar.
  2. Comprueba si se ha hecho algún cambio o comando sin aprobación y
     revierte o detente si corresponde.
  3. Responde aplicando de nuevo las reglas e incluyendo la línea
     Check:.
