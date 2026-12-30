# Plan de implementación — aprobado

Este bloque conserva el plan histórico aprobado. Su presencia no acredita que se ejecutaran todos sus pasos ni la secuencia histórica de TDD. Los procedimientos vigentes están en [README.md](README.md); las evidencias de la revisión actual aparecen más abajo.

1. **Preparar el proyecto Rust.** Crear un proyecto Cargo para una aplicación de escritorio y usar la API nativa de Windows para la ventana principal y el aviso. Añadir comentarios explicativos en español.
2. **Validar las entradas con TDD.** Escribir pruebas para un único intervalo entero, espacios, los límites válidos `1` y `100000`, valores fuera de rango como `0` y `100001`, entradas no enteras, listas rechazadas y mensajes vacíos. Verificar el fallo esperado antes de implementar cada comportamiento.
3. **Implementar los avisos recurrentes con TDD.** Simular el tiempo para comprobar que con `5` hay avisos en los minutos 5, 10 y 15, sin repetirlos entre vencimientos. Cubrir también las actualizaciones retrasadas, los cambios de intervalo y mensaje, la cancelación y el inicio de una nueva sesión. Conectar la lógica probada a un reloj monotónico en la aplicación.
4. **Construir la interfaz.** Mostrar las preguntas para pedir el intervalo y el mensaje, con las acciones **Iniciar**, **Aplicar cambios** y **Cancelar**. Mostrar los errores sin interrumpir una sesión activa y abrir una ventana de aviso que permanezca por encima de las ventanas normales.
5. **Verificar el resultado.** Ejecutar `cargo test`, `cargo fmt --check` y `cargo clippy`. Probar en Windows con otra aplicación activa y con el temporizador minimizado; comprobar también la edición y la cancelación durante una sesión. Entregar las instrucciones para compilar y ejecutar.

**Comportamiento acordado:** al cambiar el intervalo en marcha, el nuevo intervalo completo empieza a contar al confirmar. Por ejemplo, cambiar de `5` a `11` hace que el próximo aviso llegue 11 minutos después de pulsar **Aplicar cambios**. Editar solo el mensaje conserva el horario.

## Refactorización a MVC

1. Añadir pruebas de las acciones del controlador con tiempo simulado, sin abrir ventanas.
2. Separar el modelo (`src/temporizador.rs`), el controlador (`src/controlador.rs`) y la vista de Windows (`src/interfaz.rs`) conservando el comportamiento.
3. Ejecutar las pruebas, verificar la interfaz en Windows y recompilar `temporizador.exe`.

## Compilar y ejecutar

Desde PowerShell, en la carpeta del proyecto:

```powershell
cargo build --release --locked
.\target\release\temporizador.exe
```

Si el ejecutable ya está compilado, también se puede abrir con doble clic desde el Explorador de archivos. Para volver a ejecutar las pruebas de la lógica, usa `cargo test --locked`.

## T-DOC-01 — Consolidación documental

**Estado:** aprobada y completada el 2026-12-30. Las verificaciones funcionales pendientes se conservan como tareas separadas.

**Objetivo:** permitir comprender, utilizar, probar y mantener el proyecto sin depender de conversaciones anteriores, conservando el alcance aprobado y las decisiones históricas.

**Alcance autorizado:** actualizar exclusivamente `AGENTS.md`, `README.md`, `readme.txt`, `spec.md` y `task.md`; inspeccionar el repositorio y ejecutar las comprobaciones aprobadas con herramientas y dependencias locales. Los artefactos normales de los checks de Cargo no son archivos fuente ni documentación nueva.

**Referencias:** D-01, D-03, Q-06 y V-01 del [registro canónico](spec.md#registro-de-recomendaciones-arquitectura-y-principios). Al cerrar T-DOC-01, RF-17 constaba como requisito aprobado con verificación específica pendiente.

### Criterios de terminación

- [x] Inspeccionar estructura, instrucciones, documentación, stack, pruebas y cambios locales antes de editar. El árbol de trabajo estaba limpio; no se encontró un conflicto con el plan.
- [x] Actualizar los cinco documentos, conservando este plan histórico y una única ubicación canónica para las decisiones.
- [x] Registrar recomendaciones, principios, alternativas, exclusiones, origen, balance, consecuencias y condiciones de revisión.
- [x] Definir autoridad documental, comentarios, documentación idiomática y sincronización con requisitos y pruebas.
- [x] Comprobar enlaces, coherencia, identificadores, sección literal de Checks y máximo de 150 líneas en `AGENTS.md`.
- [x] Ejecutar las comprobaciones de Rust aprobadas o registrar el bloqueo concreto.
- [x] Revisar diferencias y confirmar que solo se modificaron los cinco archivos autorizados.

**Riesgo documental:** confundir un requisito aprobado con una capacidad comprobada. La política de suspensión y los resultados comunicados por el usuario se distinguen de las pruebas ejecutadas en esta revisión.

**Recuperación:** las diferencias de Git permiten identificar estos cambios documentales. Una reversión debe limitarse a cambios propios autorizados y preservar cualquier trabajo posterior del usuario; no requiere migrar datos.

## Verificación de la revisión documental

Fecha de la revisión: **2026-12-30**.

Este apartado conserva las evidencias del cierre de T-DOC-01. Las verificaciones posteriores y su estado actualizado están en [Verificación funcional y mediciones](#verificación-funcional-y-mediciones).

### Entorno inspeccionado

- Sistema de esta revisión: Microsoft Windows 10 IoT Enterprise LTSC, versión `10.0.19044`, compilación `19044`, 64 bits; consultado mediante `Get-CimInstance Win32_OperatingSystem`.
- `rustc 1.101.0 (4fe83d837 2026-12-22)`.
- Host de la herramienta: `x86_64-pc-windows-msvc`.
- `cargo 1.101.0 (6b5fa4792 2026-12-16)`.
- `rustfmt 1.12.0-stable (4fe83d837d 2026-12-22)`.
- `clippy 0.1.101 (4fe83d837d 2026-12-22)`.
- El usuario ha comunicado pruebas en Windows 10 y 11; este reporte no sustituye los resultados específicos de abajo.

Estas versiones se consultaron mediante las herramientas existentes. No determinan por sí solas la versión mínima soportada.

### Resultados

| Comprobación | Estado | Alcance de la evidencia |
|---|---|---|
| Inspección inicial y `git status --short --branch` | Ejecutada y satisfactoria | Árbol de trabajo limpio; cinco documentos existentes previstos en el plan. |
| `cargo test --locked --offline` | Ejecutada y satisfactoria, código 0 | 22 pruebas: 10 del modelo, 10 del controlador y 2 de lógica de la vista; 0 fallos. No acredita suspensión real ni interfaz completa. |
| `cargo fmt --check` | Ejecutada y satisfactoria, código 0 | Formato del código Rust, sin correcciones necesarias. |
| `cargo clippy --locked --offline --all-targets -- -D warnings` | Ejecutada y satisfactoria, código 0 | Sin diagnósticos de Clippy; no equivale a auditoría de vulnerabilidades. |
| Revisión documental y de diferencias | Ejecutada y satisfactoria | 5 archivos autorizados; `AGENTS.md` de 97 líneas y Checks literales; 14 enlaces locales con sus anclas; 37 registros completos, incluidos 3 pendientes; RF-01 a RF-17 y 15 referencias nominales a pruebas existentes. `git diff --check` terminó con código 0. |
| `tests/interfaz_windows.ps1` | No ejecutada en esta tarea documental | Requiere binario de `release` y escritorio; no se ha modificado la interfaz. |
| Suspensión e hibernación reales | No ejecutadas; pendiente T-VER-02 | RF-17 aprobado, cumplimiento específico todavía sin comprobar. |
| Identidad del ejecutable de la raíz respecto al código | No comprobada; pendiente T-VER-05 | La existencia de `temporizador.exe` no demuestra su correspondencia con esta revisión. |
| Rendimiento y auditoría de vulnerabilidades | No ejecutados | No se han medido presupuestos ni acreditado ausencia de vulnerabilidades. |

TDD es **N/A** para esta modificación documental; no se añadió lógica. Las capas de BD son **N/A** porque no hay persistencia.

La comprobación documental se realizó por lectura y consultas locales de PowerShell/Git, sin añadir un archivo de pruebas. Confirmó las rutas modificadas, ausencia de archivos nuevos no ignorados y de cambios preparados en el índice. Las comprobaciones de Rust utilizaron herramientas y dependencias disponibles, sin instalaciones ni descargas. No hubo comprobaciones de esta tarea bloqueadas ni terminadas con errores; las verificaciones no ejecutadas se identifican en la tabla.

## Verificación funcional y mediciones

**Estado:** ejecución local y documentación completadas el 2026-12-30; quedan las pruebas no ejecutadas, los bloqueos y la incidencia indicados abajo.

**Autorización:** el 2026-12-30 el usuario aprobó ejecutar el plan de pruebas y actualizar estos cinco documentos. Autorizó también las dos solicitudes directas de suspensión y coordinó la reactivación física. Los cambios documentales anteriores estaban presentes al iniciar esta fase y se conservaron.

**Entorno y versión:** Windows 10 IoT Enterprise LTSC x64, compilación 19044, con las herramientas indicadas arriba. Código de la revisión `607ff7af463c685117e39c770e8d54a5b5b1a794`. `git diff --exit-code HEAD -- src Cargo.toml Cargo.lock tests actualizar-ejecutable.ps1` terminó con código 0 antes y después de los ensayos.

**Preparación:** `cargo build --release --locked --offline` terminó con código 0. Se utilizó `target\release\temporizador.exe`. El script de interfaz se ejecutó tal como está versionado. Los ensayos adicionales reutilizaron sus ayudantes Win32 en comprobaciones C# compiladas en memoria mediante PowerShell y las bibliotecas instaladas; no se añadieron a la batería versionada.

| Comprobación | Resultado de esta fase |
|---|---|
| Compilación `release` | Satisfactoria, sin descargas. |
| T-VER-01: recorrido de interfaz | Satisfactorio; aviso observado a los 60,10 s. |
| T-VER-02: suspensión S3 | Dos escenarios satisfactorios en el equipo indicado, con evidencias de energía de Windows. |
| T-VER-02: hibernación | Bloqueada: `powercfg /a` indica que no está habilitada, tanto antes como después de los ensayos. |
| T-VER-03: compatibilidad local | Satisfactoria en la combinación Windows 10 x64 indicada. |
| T-VER-03: Windows 11 y versión mínima de Rust | No ejecutadas por falta de los entornos correspondientes. |
| T-VER-04: consumo y repetición | Tres mediciones satisfactorias con el alcance exploratorio descrito. |
| INC-01: preparación inicial del ensayo prolongado | Fallida antes de iniciar la cuenta; no reproducida en el diagnóstico ni en la repetición. Causa pendiente. |
| T-VER-05: identidad del ejecutable | Copias de raíz y `release` idénticas por tamaño y SHA-256. |
| Auditoría automatizada de vulnerabilidades | Bloqueada: las herramientas comprobadas no están disponibles. El inventario de dependencias sí se obtuvo. |
| Coherencia documental después de registrar resultados | Satisfactoria: enlaces, registro, referencias, Checks, alcance y diferencias comprobados. |

Los ensayos cerraron los procesos que ellos mismos crearon. Las comprobaciones de esta fase no implementan funciones nuevas: TDD y capas BD son N/A. Los 22 tests unitarios, formato y Clippy conservan la evidencia anterior para el mismo código; no se presentan como una ejecución nueva de esta fase.

### T-VER-01 — Recorrido de interfaz

- **Estado:** ejecutada y satisfactoria en el entorno indicado.
- **Referencia:** RF-01 a RF-16 e INV-10.
- **Preparación:** compilar el binario de `release` correspondiente al código que se vaya a verificar y disponer de un escritorio de Windows.
- **Verificación:** ejecutar el script existente siguiendo README; registrar entorno, versión del código, resultado y cualquier error.
- **Terminación:** acreditar los flujos que el script realmente comprueba; no extender su resultado a foco en todos los casos, bloqueo, pantalla completa, suspensión o hibernación.

Comando: `powershell.exe -NoProfile -File .\tests\interfaz_windows.ps1`, código 0. Resultado comunicado por el script: validación, cuenta regresiva, edición, aviso a los **60,10 s** con la principal minimizada, cancelación y cierre. Sus observaciones sobre la ventana de referencia no acreditan otros escritorios, modos de pantalla o plataformas.

### T-VER-02 — Suspensión e hibernación

- **Estado:** S3 satisfactorio en los dos escenarios siguientes; hibernación bloqueada y Windows 11 pendiente.
- **Referencia:** R-03, RF-17 e INV-11.
- **Preparación:** tarea autorizada sobre un equipo en el que puedan comprobarse por separado suspensión e hibernación, sin cambiar su configuración implícitamente.
- **Escenarios:** reanudar antes del primer vencimiento y después de varios intervalos; observar un único aviso vencido y el siguiente en la frecuencia original. Comprobar además que edición y cancelación siguen disponibles.
- **Ejemplo de aceptación:** el ejemplo temporal de RF-17, contabilizando el tiempo dormido. Registrar tiempos y presentación efectiva, admitiendo las limitaciones de Windows de RF-16 y sin inventar una tolerancia de entrega garantizada.
- **Evidencia:** versión y arquitectura de Windows, modo comprobado, binario/código probado, tiempos y resultado. Registrar por separado modos no disponibles o no ejecutados.
- **Terminación:** pruebas reales de los escenarios en los entornos que se declaren compatibles. Los tests con tiempo simulado no sustituyen esta comprobación.
- **Si falla:** registrar la discrepancia y proponer una tarea de corrección con archivos y pruebas; no cambiar silenciosamente la política aprobada.

#### Método y alcance de la evidencia

`powercfg /a` anunció S3 disponible, hibernación no habilitada y S0 de bajo consumo no soportado por el firmware. Como el usuario no encontraba «Suspender» en el menú, autorizó solicitar S3 mediante `System.Windows.Forms.Application.SetSuspendState(PowerState.Suspend, false, false)` y reactivar después el equipo. No se habilitó hibernación ni se modificaron opciones persistentes de energía.

Se observó el tiempo UTC desde la orden de inicio, la cuenta de la interfaz y las notificaciones de reanudación `WM_POWERBROADCAST` 7 y 18. Se contrastaron además los eventos del proveedor `Microsoft-Windows-Power-Troubleshooter`, ID 1, con `TargetState=4` y `EffectiveState=4` (S3). Los campos `SleepTime` y `WakeTime` proporcionan las marcas UTC de cada ciclo; no se dedujo su duración únicamente de la hora de recepción de una notificación.

| Escenario | Observación de la aplicación | Resultado |
|---|---|---|
| Antes del primer vencimiento, intervalo de 600 s | Transcurridos 40,7049 s, la cuenta pasó de 600 a 560 s; el cálculo esperado también era 560. No apareció un aviso anticipado. | Satisfactorio; edición del mensaje, cancelación y cierre funcionaron después. |
| Después de varios vencimientos, intervalo de 60 s | Reanudación y primer aviso observados en el segundo 143,2184: habían vencido dos intervalos. Al cerrar ese aviso no apareció otro hasta el segundo 180,2205, correspondiente al vencimiento original de 180 s. | Satisfactorio; sin cola visible de avisos, la edición del mensaje se reflejó en el siguiente y cancelación/cierre funcionaron. |

En el segundo escenario, la primera lectura de cuenta fue 38 s frente a 37 calculados por UTC. Se permitió una diferencia de un segundo por redondeo y actualización/muestreo de la etiqueta; el aviso siguiente comprobó directamente el mantenimiento de la frecuencia. Las ventanas de observación del ensayo no establecen una garantía general de latencia.

| Ciclo | Registro de energía | `SleepTime` UTC | `WakeTime` UTC |
|---|---|---|---|
| Breve | ID 1, registro 69499 | `2026-12-30T11:49:15.1404979Z` | `2026-12-30T11:49:55.8084108Z` |
| Varios vencimientos | ID 1, registro 69524 | `2026-12-30T15:20:21.4248536Z` | `2026-12-30T15:22:44.6342961Z` |

Estos resultados acreditan los casos S3 descritos en ese equipo. RF-17 sigue parcialmente pendiente por hibernación, Windows 11 y cualquier otra combinación que se pretenda certificar.

### T-VER-03 — Compatibilidad y entorno mínimo

- **Estado:** verificación local realizada; matriz completa y mínimo de compilación pendientes.
- **Referencias:** PN-01 y PN-02.
- **Trabajo pendiente:** concretar matriz de Windows y comprobar el entorno mínimo de compilación mediante una tarea específica.
- **Terminación:** documentar únicamente combinaciones y versiones verificadas, diferenciándolas del reporte general del usuario y del host de las herramientas.

| Entorno | Evidencia |
|---|---|
| Windows 10 IoT Enterprise LTSC 19044 x64, Rust/Cargo 1.101.0, destino MSVC x64 | Compilación, interfaz, dos casos S3 y mediciones de esta fase; pruebas unitarias y checks de T-DOC-01 para el mismo código. |
| Windows 11 | Reporte del usuario conservado; no se facilitó un entorno Windows 11 para ejecutar estos ensayos. |
| Versiones mínimas de Rust y otras arquitecturas | No verificadas. `rustup toolchain list` solo mostró `stable-x86_64-pc-windows-msvc`, activo y predeterminado. |

La versión de Rust requerida por una dependencia no determina la mínima de toda la aplicación. PN-01 y PN-02 permanecen pendientes; completar su evidencia requiere preparar los entornos correspondientes con autorización.

### T-VER-04 — Mediciones de rendimiento

- **Estado:** mediciones exploratorias completadas, con INC-01 registrada y objetivos numéricos todavía pendientes.
- **Referencias:** Q-01, Q-02 y PN-03.
- **Carga:** una sesión por instancia; observar sesiones prolongadas y mensajes largos.
- **Mediciones:** retraso de presentación, CPU y memoria, con entorno y condiciones reproducibles.
- **Terminación:** registrar resultados antes de proponer objetivos u optimizaciones; cualquier límite nuevo requiere aprobación.

#### Método

Una instancia por ensayo, principal minimizada y avisos cada 60 s. Mensaje corto: `Pausa` (5 unidades UTF-16). Mensaje largo: `Pausa á ` repetido 3750 veces (30.000 unidades UTF-16); se comprobó su contenido completo en la entrada y en cada aviso.

Los dos primeros ensayos midieron 10 s de reposo, aproximadamente 125 s activos y 5 s tras cancelar. El ensayo prolongado observó 605 s activos y diez avisos en un mismo proceso. Se cerró cada aviso para observar el siguiente y se comprobó cancelación y salida normal al terminar.

Se tomaron muestras de memoria aproximadamente cada segundo y, en el ensayo prolongado, también al observar cada aviso. La CPU se obtuvo de la diferencia de `Process.TotalProcessorTime`; el porcentaje equivale a un núcleo lógico: `100 × segundos de CPU / segundos observados`. Memoria privada y conjunto de trabajo (*working set*) son métricas distintas; sus máximos son los muestreados, no límites garantizados.

La detección de avisos solicitaba pausas de 20 ms entre observaciones. Los retrasos se midieron respecto al instante anterior a enviar **Iniciar** y sus múltiplos de 60 s; incluyen envío, planificación y muestreo. No equivalen a una medida exacta de latencia interna ni a un acuerdo de nivel de servicio.

| Mensaje / ensayo | Tramo activo | Avisos completos | CPU acumulada | CPU media, equivalente a un núcleo | Máximo de working set muestreado | Máximo de memoria privada muestreada | Retrasos observados |
|---|---|---|---|---|---|---|---|
| 5 unidades UTF-16 | 125,022 s | 2 | 31,250 ms | 0,0250 % | 8,793 MiB | 1,750 MiB | 160,290 y 228,670 ms |
| 30.000 unidades UTF-16 | 125,016 s | 2 | 296,875 ms | 0,2375 % | 8,934 MiB | 2,020 MiB | 301,369 y 266,998 ms |
| 30.000 unidades UTF-16, prolongado | 605,006 s | 10 | 2234,375 ms | 0,3693 % | 9,391 MiB | 2,242 MiB | Mínimo 223,388; máximo 437,312; media 344,455 ms |

En los tramos breves de reposo y tras cancelar no hubo incremento de CPU medible en la resolución del contador; no significa consumo nulo en cualquier ejecución.

El ensayo prolongado comenzó en `2026-12-30T15:30:43.7100245Z` y recogió 601 muestras de memoria. La memoria privada pasó de 1.835.008 a 2.224.128 bytes, con máximo muestreado de 2.351.104 bytes; el máximo de working set fue 9.846.784 bytes. No se infiere ausencia general de fugas a partir de diez minutos.

Instantes observados de sus diez avisos, en segundos desde **Iniciar**: `60.2455`, `120.2631`, `180.3750`, `240.3502`, `300.4329`, `360.3869`, `420.4373`, `480.2234`, `540.3202`, `600.4100`. Se conservó el mensaje completo en todos y la principal permaneció minimizada.

#### INC-01 — Fallo no reproducido durante la preparación

El primer intento del ensayo prolongado terminó con código 1 y el error **«El control no acepto el texto»**, antes de iniciar la cuenta. Esa salida no identificó el campo ni el código de error Win32; su causa no está confirmada.

Se realizó un diagnóstico puntual esperando `WaitForInputIdle`, comprobando controles válidos pertenecientes al proceso de prueba y observando `WM_SETTEXT`. El intervalo y el mensaje completo fueron aceptados, con retorno de API 1, resultado de mensaje 1 y error Win32 0; duraciones observadas de 1,078 y 133,391 ms respectivamente.

La repetición del ensayo prolongado añadió a su preparación en memoria la espera de entrada y validación de controles; completó los diez avisos y el cierre. El script versionado y la aplicación no se modificaron. Este resultado no demuestra por sí solo la causa del fallo inicial: la incidencia se conserva como **no reproducida, con causa pendiente**, para investigarla si vuelve a aparecer.

### T-VER-05 — Correspondencia del ejecutable entregado

- **Estado:** comprobada, copias idénticas en esta revisión.
- **Referencia:** V-01 y procedimiento de actualización de README.
- **Procedimiento:** tras compilar la revisión identificada, comparar tamaño y SHA-256 de la copia de la raíz y de `target\release\temporizador.exe`.
- **Terminación:** evidencia de compilación y actualización; no deducir identidad por el nombre del archivo ni por probar otra copia.

Ambas copias midieron **152.064 bytes** y dieron el mismo SHA-256:

```text
17801BBA88C8B99D12455E4A62D51C76F3B2975FBDE83FB82D2522520F8D3870
```

La comparación se realizó con `Get-FileHash -Algorithm SHA256` después de la compilación satisfactoria. No fue necesario reemplazar la copia de la raíz. La evidencia corresponde a estos bytes y a esta revisión, no a futuros ejecutables.

### Dependencias y auditoría

`cargo metadata --locked --offline --format-version 1` terminó satisfactoriamente e identificó `windows-sys 0.61.2` y su dependencia `windows-link 0.2.1`, coherentes con `Cargo.lock`.

`cargo --list` y la consulta de comandos disponibles no encontraron `cargo-audit`, `cargo-deny` ni `osv-scanner`. La auditoría automatizada de vulnerabilidades queda **bloqueada por falta de herramienta**; no se instaló ninguna ni se atribuye al inventario o a Clippy una garantía de ausencia de vulnerabilidades.

### Cierre de esta fase

- [x] Ejecutar la prueba de interfaz sobre el binario de `release`.
- [x] Verificar dos suspensiones S3 reales y documentar el bloqueo de hibernación.
- [x] Medir mensajes cortos, largos y diez avisos consecutivos, conservando INC-01.
- [x] Comprobar identidad del ejecutable e inventario de dependencias.
- [x] Identificar los entornos y herramientas que faltan para las pruebas restantes.
- [x] Actualizar las referencias documentales afectadas sin presentar resultados parciales como garantías generales.
- [x] Comprobar coherencia final, enlaces, sección literal de Checks, alcance de archivos y diferencias.

La revisión final por lectura y consultas locales de PowerShell/Git confirmó **15 enlaces locales y sus anclas**, **37 registros completos** (3 pendientes), **17 requisitos**, **12 invariantes** y **15 referencias nominales a pruebas existentes**. Todas las referencias internas a requisitos, decisiones, tareas e incidencias se resolvieron. `AGENTS.md` conserva 97 líneas y el bloque literal de Checks.

Se revisaron las diferencias de los cinco documentos aprobados; no había archivos nuevos no ignorados ni cambios preparados en el índice. La revisión de código siguió siendo la identificada arriba y `git diff --check` terminó con código 0. Este cierre documental conserva los límites de las pruebas, el historial de T-DOC-01 y la causa pendiente de INC-01.
