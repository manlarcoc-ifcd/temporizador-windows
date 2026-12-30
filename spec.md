# Especificación: temporizador de avisos para Windows

## Objetivo, destinatarios y alcance

Aplicación local para que una persona reciba un mensaje cada X minutos sin tener que vigilar continuamente el reloj. Puede utilizarla quien la necesite; el mantenimiento está a cargo del propietario del proyecto. Cada instancia mantiene una sesión.

El alcance aprobado comprende Windows 10 y 11, intervalo y mensaje configurables, cuenta regresiva, edición, cancelación, avisos sobre ventanas normales y tratamiento de retrasos y reintentos. El usuario ha comunicado pruebas en ambos sistemas; esto no acredita todas sus versiones, arquitecturas o escenarios.

Quedan fuera del alcance:

- Guardar ajustes o historial al cerrar.
- Gestionar varias sesiones dentro de una misma instancia.
- Cuentas, autenticación, sincronización, BD y servicios externos.
- Avisar con la aplicación cerrada o mientras el equipo permanece suspendido.
- Usos críticos que requieran entrega puntual garantizada.

Esta SPEC define el contrato aprobado. El estado implementado y las verificaciones deben contrastarse con el código, las pruebas y [task.md](task.md). RF-17 cuenta con dos escenarios reales de S3 verificados en Windows 10; hibernación y Windows 11 siguen pendientes.

## Clasificación y método

**Nivel 2 — Medio, de baja complejidad técnica. Confianza: media.**

La clasificación conservadora considera su disponibilidad para terceros y mantenimiento continuado; no depende del número de archivos.

| Dimensión | Evaluación |
|---|---|
| Impacto | Bajo dentro del uso de recordatorios generales aprobado. |
| Reversibilidad | Alta: estado en memoria, cambios locales y ausencia de migraciones. |
| Criticidad | Baja: la entrega puntual garantizada para usos críticos queda excluida. |
| Complejidad | Baja: aplicación local, MVC y una frontera con Windows. |
| Exposición | Superficie técnica limitada, sin red ni cuentas; compatibilidad y distribución a equipos de terceros elevan prudentemente el nivel. |

El volumen de distribución y la matriz de equipos no están determinados. Uso estrictamente personal podría justificar Nivel 1; criticidad elevada, integraciones o datos importantes obligarían a reevaluar el nivel.

El método combina **SDD** (desarrollo guiado por especificaciones) para contratos e invariantes con **ODD** (desarrollo orgánico incremental) para cambios locales. La orientación 30 % SDD / 70 % ODD no es una cuota. ODD conserva alcance, pruebas y documentación. Las decisiones M-01 a M-04 concretan su aplicación.

## Iniciar una sesión

Antes de empezar, la aplicación hace dos preguntas: **¿Cada cuántos minutos quieres recibir un aviso?** y **¿Qué mensaje quieres que se muestre?**. El botón **Iniciar** valida las respuestas y empieza a contar desde cero.

- **RF-01 — Intervalo en minutos:** acepta un solo número entero entre **1 y 100 000**, ambos incluidos. Admite espacios alrededor del número.
- **RF-02 — Mensaje:** pide una frase que se utilizará en todos los avisos mientras no se cambie. Acepta texto con acentos y otros caracteres Unicode. Si el campo está vacío o solo contiene espacios, la aplicación explica el error.
- **RF-03 — Repetición:** el primer aviso aparece al cumplirse el intervalo. Después se repite con la misma frecuencia hasta que se cancele el temporizador o se cierre la aplicación. Por ejemplo, con `5` aparecen avisos en los minutos 5, 10 y 15; con `11`, en los minutos 11, 22 y 33.
- **RF-04 — Cuenta:** mientras está en marcha, la ventana principal indica el tiempo restante hasta el próximo aviso en minutos y segundos. Cambiar solo el mensaje conserva la cuenta; cambiar el intervalo la reinicia.
- **RF-05 — Entrada inválida:** muestra un mensaje en español y no inicia la sesión ni modifica la programación de una sesión que ya esté activa.

## Editar y cancelar

- **RF-06 — Confirmación:** durante una sesión se pueden cambiar el intervalo, la frase o ambos y confirmar con **Aplicar cambios**. Editar los campos antes de confirmar no cambia los avisos.
- **RF-07 — Nuevo intervalo:** si se confirma un intervalo distinto, la cuenta reinicia en ese momento: el siguiente aviso llega tras el nuevo intervalo completo.
- **RF-08 — Nuevo mensaje:** cambiar la frase deja intactos los horarios y se aplica a los avisos siguientes.
- **RF-09 — Detención:** **Cancelar** detiene la repetición y cierra la ventana de aviso, si está visible. Cerrar la aplicación también detiene el temporizador.
- **RF-10 — Nueva sesión:** después de cancelar se puede iniciar otra sesión con los valores que figuren en los campos.

## Mostrar los avisos

- **RF-11 — Presentación:** cada vez que vence el intervalo, se muestra la frase en una ventana que queda por encima de las ventanas normales del escritorio, aunque la aplicación principal esté minimizada. Si está minimizada, el aviso aparece sin pedir el foco; si no lo está, se intenta activar el aviso en primer plano cuando Windows lo permite.
- **RF-12 — Ventana reutilizable:** el aviso se puede cerrar sin detener la sesión y no bloquea la edición ni la cancelación. Si llega otro aviso mientras la ventana sigue abierta, se actualiza la misma ventana.
- **RF-13 — Retrasos:** los avisos se calculan con tiempo transcurrido. Si la aplicación se retrasa y vence más de un intervalo, muestra un solo aviso al reanudarse; el siguiente mantiene la frecuencia prevista, sin acumular el retraso.
- **RF-14 — Entrega fallida:** si Windows no acepta el mensaje o no permite mostrar la ventana, el aviso sigue pendiente y se reintenta al comprobar de nuevo el reloj. Que Windows no conceda el foco no cuenta como fallo si la ventana se mostró por encima de las ventanas normales.
- **RF-15 — Error persistente:** si pasan dos segundos desde el primer intento fallido y el aviso aún está pendiente, la cuenta muestra un mensaje de reintento. El mensaje desaparece al mostrar el aviso correctamente, cancelar o confirmar un intervalo distinto.
- **RF-16 — Límites de Windows:** Windows no garantiza que una aplicación pueda ganar el foco o superponerse al escritorio seguro del control de cuentas de usuario (UAC), a la pantalla de bloqueo ni a todas las aplicaciones en pantalla completa exclusiva. El objetivo verificable es que el aviso se sitúe por encima de las ventanas normales del escritorio sin depender de que el temporizador tenga el foco.

## Suspensión e hibernación

**RF-17 — Requisito aprobado; verificación parcial por entorno y modo.** El tiempo suspendido o hibernado debe contar como transcurrido. Al reanudar, si venció el intervalo y la aplicación puede procesar y presentar el aviso, debe mostrar uno solo y conservar la frecuencia original. Si todavía no venció, debe continuar la cuenta correspondiente. No se acumulan avisos perdidos ni se despierta el equipo para mostrarlos.

Ejemplo: intervalo de cinco minutos, suspensión en el minuto dos y reanudación veinte minutos después. Ha transcurrido el minuto 22 desde el inicio: corresponde un aviso al volver y el siguiente en el minuto 25, tres minutos después.

La alternativa de pausar la cuenta durante la suspensión no fue elegida. Las pruebas que simulan `Duration` y el script actual de interfaz no acreditan por sí solos RF-17 en un equipo suspendido o hibernado.

T-VER-02 de `task.md` registra dos ensayos adicionales de S3 en Windows 10 IoT Enterprise LTSC x64, compilación 19044: reanudación antes del primer vencimiento y después de dos intervalos. Ambos fueron satisfactorios, incluyendo edición y cancelación posteriores. La hibernación está bloqueada por la configuración actual del equipo; S3 en Windows 11 y otros modos siguen sin verificarse en esta revisión.

## Invariantes y criterios de aceptación

Las reglas de entrada y tiempo son del modelo; el controlador aplica las condiciones de cada acción; la vista garantiza la interacción con Windows y comunica su resultado. No hay reglas de integridad persistente.

| ID / requisitos | Regla y motivo | Categoría y responsable | Criterio y prueba pertinente |
|---|---|---|---|
| INV-01 / RF-01, RF-02 | Solo crear ajustes válidos; evitar intervalos imposibles y mensajes vacíos. | Entrada y negocio: modelo. La UI presenta el error. | Aceptar ambos extremos, espacios y Unicode; rechazar listas, decimales, signos y mensajes en blanco. Pruebas de validación en `src/temporizador.rs`. |
| INV-02 / RF-05, RF-06 | Validar todo antes de mutar; editar campos no confirma cambios. | Estado: modelo y controlador; evento de confirmación en vista. | `una_edicion_invalida_conserva_el_intervalo_y_el_mensaje` y `los_errores_indican_que_campo_corregir_sin_cambiar_el_aviso`. |
| INV-03 / RF-03, RF-13 | Mantener frecuencia desde el inicio y consumir una sola entrega por vencimiento atendido. | Tiempo: modelo. | `repite_el_aviso_cada_cinco_minutos_desde_el_inicio` y `tras_un_retraso_avisa_una_vez_y_mantiene_la_frecuencia_original`. |
| INV-04 / RF-07, RF-08 | Solo un intervalo numéricamente distinto reinicia la cuenta; cambiar mensaje conserva horarios. | Estado y tiempo: modelo. | `cambiar_el_intervalo_cuenta_desde_la_confirmacion` y `cambiar_solo_el_mensaje_conserva_el_horario`; incluye equivalencia de `005` y `5`. |
| INV-05 / RF-09, RF-10, RF-12 | Cancelar detiene; cerrar solo el aviso no detiene; una nueva sesión es independiente. | Modelo y coordinación del controlador; ocultación en vista. | `cancelar_borra_la_sesion_y_permite_empezar_de_nuevo`, `cerrar_el_aviso_lo_oculta_y_cancelar_detiene_la_repeticion` y recorrido de cancelación de la prueba de interfaz. |
| INV-06 / RF-05, RF-14 | Acciones incompatibles con el estado y confirmaciones antiguas no alteran otra programación. | Controlador y modelo. | `las_acciones_fuera_del_estado_correcto_no_alteran_la_sesion` y `confirmar_un_aviso_anterior_no_consume_el_de_una_programacion_nueva`. |
| INV-07 / RF-14 | Consultar un aviso no lo consume; un fallo permite reintentar sin intentos simultáneos del controlador. | Controlador y modelo, con resultado de la vista. | `un_aviso_fallido_se_reintenta_hasta_que_la_vista_lo_muestra` y prueba de confirmación anterior. La respuesta real de Win32 necesita integración. |
| INV-08 / RF-15 | Medir el error desde el primer fallo, sin reiniciarlo en cada reintento. | Modelo; presentación en vista. | `un_fallo_persistente_se_indica_hasta_que_el_aviso_consigue_mostrarse`. Los caminos de cancelación y cambio de intervalo se deben verificar también al modificarlos. |
| INV-09 / RF-04 | Cuenta y aviso usan la misma programación; redondear segundos restantes hacia arriba. | Modelo y formato en vista. | `la_cuenta_redondea_hacia_arriba_y_conserva_el_horario_tras_un_aviso_tardio` y prueba de cuenta/edición en `tests/interfaz_windows.ps1`. |
| INV-10 / RF-11, RF-12, RF-16 | El aviso puede mostrarse sobre ventanas normales con la principal minimizada; el foco no es garantía de entrega. | Integración con SO: vista. | La prueba de interfaz comprueba visibilidad, orden sobre otra ventana y que la principal siga minimizada. No cubre todos los casos de foco, bloqueo o pantalla completa. |
| INV-11 / RF-17 | Incluir suspensión/hibernación sin generar una cola de avisos. | Tiempo suministrado por Windows y programación del modelo. | T-VER-02: dos escenarios S3 satisfactorios en Windows 10; hibernación y Windows 11 pendientes. La prueba real no es sustituible por tiempo simulado. |
| INV-12 / RF-04, RF-15 | Recordar como mostrada solo una escritura confirmada de la etiqueta; reintentar si falla. | Estado de presentación: vista. | `reintenta_el_mismo_estado_hasta_confirmar_la_escritura` y `espera_a_que_termine_la_escritura_antes_de_actualizar_otro_estado`. |

Esta tabla identifica garantías y pruebas existentes o necesarias; no declara que se hayan ejecutado. Los resultados pertenecen a `task.md`. Las pruebas de modelo/controlador no certifican la interfaz, y las de interfaz no certifican suspensión o hibernación.

## Diseño técnico

Arquitectura **MVC** (modelo, vista y controlador), sin capas adicionales:

```text
main → interfaz → controlador → temporizador
          ↓
     Win32 y reloj real
```

El diagrama representa dependencias. Las acciones y sus resultados viajan por los contratos entre vista, controlador y modelo; la vista no accede directamente al modelo.

| Módulo | Propósito y contratos relevantes |
|---|---|
| `src/main.rs` | Iniciar la vista y comunicar el resultado de ejecución. La interfaz solo se incluye al compilar para Windows. |
| `src/temporizador.rs` | Validar ajustes; conservar la sesión; calcular cuenta y vencimientos desde tiempo recibido; registrar éxito o fallo. `INTERVALO_VALIDO` es la fuente técnica de los límites. |
| `src/controlador.rs` | Recibir `Accion`, comprobar estado, coordinar al modelo y devolver `Actualizacion`. Conservar el vencimiento del intento en curso y terminarlo con el resultado recibido. |
| `src/interfaz.rs` | Construir controles, traducir eventos, leer `Instant`, presentar estados y confirmar resultados de Win32. Evitar mantener préstamos del estado durante llamadas que puedan generar otros eventos. |

El modelo y el controlador reciben `Duration` y no acceden a Win32, archivos ni red. No necesitan una interfaz de reloj adicional. La vista integra la infraestructura porque no existe otra consumidora que justifique separarla.

### Flujos principales

1. **Inicio o edición:** la vista copia los campos al confirmar y envía la acción; el controlador comprueba si corresponde; el modelo valida ambos ajustes antes de cambiarlos; la vista muestra el resultado y actualiza controles.
2. **Pulso:** Windows solicita comprobar el reloj; la vista proporciona tiempo transcurrido. Un pulso no representa por sí mismo un vencimiento.
3. **Aviso:** el controlador obtiene el vencimiento pendiente y devuelve texto propio para presentarlo. La vista intenta escribir y mostrar la ventana; el controlador comunica al modelo el resultado y libera el intento.
4. **Reintento:** un fallo no consume el vencimiento. El modelo conserva el primer fallo; un pulso posterior permite intentarlo de nuevo. La etiqueta de la cuenta también distingue escrituras intentadas de confirmadas.
5. **Cancelación:** el modelo descarta la sesión; la vista oculta el aviso y permite iniciar otra. Cerrar solo el aviso lo oculta conservando la sesión.
6. **Cierre:** se retira el estado de la aplicación, se elimina el temporizador de Windows, se destruye la ventana de aviso y termina el bucle de mensajes.

No hay conexiones a BD, SQL, ORM, repositorios, migraciones, seeds ni fixtures de datos persistentes. Añadirlos requeriría aprobar reglas y fronteras nuevas; la UI nunca accedería directamente al motor.

## Seguridad, rendimiento y límites operativos

- Validación autoritativa en modelo y condiciones de acciones en controlador; la presentación de errores pertenece a la vista.
- Permisos de usuario normal. La funcionalidad actual no necesita elevación.
- Comprobar resultados relevantes de Win32 y documentar restricciones de identificadores, punteros y búferes en las operaciones no evidentes.
- El mensaje queda en memoria y se presenta en el escritorio; no se trata como un canal privado ni se incorpora persistencia o transmisión de mensajes.
- Autenticación entre cuentas, autorización de servicios, secretos de proveedores, consultas parametrizadas e integridad SQL no son aplicables sin esas fronteras.
- Revisar dependencias y vulnerabilidades con herramientas apropiadas cuando estén disponibles y autorizadas; no añadir herramientas por rutina ni afirmar ausencia de vulnerabilidades sin revisión.

La carga acordada es una sesión por instancia. Medir retraso de presentación, CPU y memoria durante sesiones prolongadas y con mensajes largos antes de fijar objetivos u optimizar. No hay presupuestos numéricos aprobados ni un límite propio aprobado para la longitud del mensaje.

La vista solicita un pulso de Windows cada 200 ms, pero el tiempo se calcula con el reloj. Ese intervalo no constituye una garantía de latencia; la disponibilidad del escritorio y del proceso condiciona la presentación. Tampoco se promete rendimiento agregado de múltiples instancias.

T-VER-04 conserva mediciones exploratorias con mensajes cortos y largos y una sesión de diez avisos, así como una incidencia inicial de preparación no reproducida. Esos datos no fijan presupuestos ni demuestran ausencia de fugas en ejecuciones de duración arbitraria.

Persistencia, migraciones, backup y recuperación de datos son no aplicables. Para código y documentos, preferir cambios revisables y conservar historial. La actualización existente del ejecutable usa copia temporal y reemplazo; cualquier compilación o entrega pertenece al alcance de su tarea, no se presume realizada por actualizar documentación.

## Autoridad, mantenimiento y calidad documental

Dentro de las instrucciones superiores del agente:

1. Las instrucciones explícitas y el alcance aprobado delimitan lo autorizado.
2. Esta SPEC es la fuente de requisitos, invariantes y criterios de aceptación.
3. Las decisiones arquitectónicas aceptadas son autoridad sobre su elección y motivos. Actualmente están en el registro siguiente; un ADR futuro aceptado se referenciaría desde él.
4. El diseño técnico debe ser coherente con requisitos y decisiones. Actualmente está en esta SPEC; no existe un `design.md` separado.
5. `task.md` concreta trabajo, criterios de terminación y evidencias.
6. `AGENTS.md` establece el comportamiento y las comprobaciones del agente.
7. `README.md` ofrece entrada y procedimientos; `readme.txt`, uso del ejecutable.

El código y los tests representan implementación, no reemplazan automáticamente lo aprobado. Ante contradicciones entre documentos aprobados, detener los cambios afectados, identificar el conflicto y pedir aclaración; no reconciliarlo silenciosamente.

Los cambios de comportamiento actualizan requisitos, implementación, pruebas y documentos afectados dentro del alcance autorizado. Cambiar una decisión exige conservar la anterior, registrar el motivo y la nueva decisión y actualizar sus referencias. No se borran descartes históricos.

La documentación y los comentarios se mantienen en español. Un desarrollador nuevo debe poder localizar propósito, responsabilidades, flujos, requisitos, ejecución, pruebas, limitaciones y motivos. El README enlaza sus fuentes; el manual no reproduce todos los procedimientos técnicos.

Los comentarios `//` explican decisiones no evidentes. La documentación idiomática `//!` y `///` se usa donde aporte valor a módulos y contratos: propósito, parámetros no evidentes, errores, efectos, precondiciones e invariantes. No sustituye a un diseño legible ni exige describir funciones triviales. Las restricciones Win32 y de reentrada merecen contexto específico cuando se toque su código.

No se declara terminada una tarea con documentación relevante obsoleta. La revisión debe comprobar enlaces, coherencia, responsabilidades, trazabilidad, límites y resultados de verificación. `AGENTS.md` contiene el control operativo literal.

## Registro de recomendaciones, arquitectura y principios

Ubicación canónica del registro. **U**: usuario; **E**: evidencia del repositorio; **A**: recomendación del agente. Las recomendaciones de la propuesta fueron aprobadas explícitamente el **2026-12-30**; aprobación documental no significa ejecución o verificación de una funcionalidad.

Estados: **ADOPTADO**, aprobado y aplicable; **ADAPTADO**, aprobado con ajustes; **DESCARTADO**, evaluado y rechazado para este alcance; **PENDIENTE**, necesita información o aprobación; **NO APLICABLE**, no existe actualmente la necesidad correspondiente.

Cada entrada conserva identificador, categoría, origen, decisión, estado, motivo, alternativas consideradas, balance, consecuencias y condición de revisión. No se atribuyen al usuario los descartes originalmente propuestos por criterio técnico del agente.

### R-01 — Continuidad de MVC
- **Categoría / origen / estado:** arquitectura; E + A; **ADOPTADO**.
- **Decisión y motivo:** conservar el MVC existente porque separa las reglas de Windows y permite probarlas sin ventanas.
- **Alternativas:** capas adicionales (A-01) y hexagonal completa (A-02), descartadas por criterio técnico ratificado en el plan.
- **Balance:** facilita pruebas y localización de cambios; exige coordinar los contratos entre tres módulos.
- **Consecuencias:** conservar dirección de dependencias y tiempo recibido por el dominio.
- **Reconsiderar:** nuevas interfaces o infraestructuras que necesiten sustitución real.

### R-02 — Registro dentro de la SPEC
- **Categoría / origen / estado:** documentación; A; **ADAPTADO**.
- **Decisión y motivo:** concentrar aquí las decisiones; la propuesta inicial para un posible Nivel 1 se extiende al Nivel 2 aprobado, que también admite esta ubicación.
- **Alternativas:** registro independiente en `docs/architecture/decisions.md`; no necesario con el tamaño y las fronteras actuales.
- **Balance:** reúne contexto y motivos; aumenta la extensión de esta SPEC.
- **Consecuencias:** el resto de documentos referencia este registro y no conserva copias completas.
- **Reconsiderar:** dificultad real de consulta o decisiones que requieran ADRs independientes.

### R-03 — Tiempo durante suspensión e hibernación
- **Categoría / origen / estado:** tiempo; U, aceptando recomendación A; **ADOPTADO**.
- **Decisión y motivo:** aplicar RF-17; conservar ritmo y evitar avisos acumulados.
- **Alternativas:** pausar la cuenta, no elegida por el usuario al aceptar la opción 1.
- **Balance:** mantiene frecuencia; puede presentar un aviso inmediatamente al reanudar.
- **Consecuencias:** T-VER-02 acredita dos casos reales de S3 en el entorno Windows 10 probado. Hibernación y Windows 11 siguen pendientes; la aceptación de la política no sustituye esas pruebas.
- **Reconsiderar:** petición de contar exclusivamente tiempo con el equipo despierto.

### R-04 — Consolidación del alcance
- **Categoría / origen / estado:** producto; U, aceptando recomendación A; **ADOPTADO**.
- **Decisión y motivo:** consolidar los recordatorios locales y las exclusiones descritas, suficientes para el objetivo indicado.
- **Alternativas:** ampliar ahora, por ejemplo guardando los últimos ajustes; fuera del alcance elegido por el usuario, no prohibido para siempre.
- **Balance:** reduce trabajo y mantenimiento; cada apertura requiere introducir los ajustes.
- **Consecuencias:** nuevas funcionalidades necesitan propuesta y aprobación diferenciadas.
- **Reconsiderar:** necesidad de uso concreta aceptada por el mantenedor.

### D-01 — Nivel 2 de baja complejidad técnica
- **Categoría / origen / estado:** clasificación; A + datos U; **ADOPTADO**.
- **Decisión y motivo:** clasificación conservadora por disponibilidad para terceros y mantenimiento continuado, con la matriz de riesgo anterior.
- **Alternativas:** Nivel 1 fue candidato provisional durante el diagnóstico, nunca decisión aprobada.
- **Balance:** mejora trazabilidad de mantenimiento y compatibilidad; añade trabajo documental.
- **Consecuencias:** rigor híbrido y `AGENTS.md` limitado a 150 líneas, sin imponer infraestructura de producto distribuido.
- **Reconsiderar:** cambios de destinatarios, criticidad, persistencia, integraciones o impacto.

### D-02 — Rust y Win32
- **Categoría / origen / estado:** tecnología; E + A; **ADOPTADO**.
- **Decisión y motivo:** conservar Rust edición 2024 y `windows-sys`; ya resuelven la aplicación local construida.
- **Alternativas:** no se evaluó un framework sustituto concreto; una migración no responde a una necesidad aprobada.
- **Balance:** pocas dependencias y controles nativos; trabajo manual y contratos `unsafe` de Win32.
- **Consecuencias:** mantener la frontera con Windows aislada y comprobar su integración.
- **Reconsiderar:** nueva plataforma o complejidad de presentación que justifique comparar soluciones.

### M-01 — SDD
- **Categoría / origen / estado:** metodología; A; **ADAPTADO**.
- **Decisión y motivo:** especificar tiempo, estados, invariantes y fronteras sensibles, donde un cambio altera comportamiento observable.
- **Alternativas:** especificar cada función; descartado por coste sin beneficio proporcional.
- **Balance:** contrato verificable; requiere actualizarlo cuando cambie el comportamiento.
- **Consecuencias:** RF e INV guían criterios de aceptación y pruebas, sin documentos por cambio trivial.
- **Reconsiderar:** mayor riesgo o contratos entre componentes con consecuencias relevantes.

### M-02 — ODD
- **Categoría / origen / estado:** metodología; A; **ADOPTADO**.
- **Decisión y motivo:** cambios pequeños guiados por código, pruebas y retroalimentación dentro del alcance aprobado.
- **Alternativas:** someter toda mejora interna a especificación formal detallada; innecesario para cambios locales reversibles.
- **Balance:** iteración sencilla; necesita disciplina para no alterar contratos implícitamente.
- **Consecuencias:** conservar tests y documentación pertinente; ODD no autoriza ampliar el alcance.
- **Reconsiderar:** cambios que dejan de ser locales o reversibles.

### M-03 — TDD
- **Categoría / origen / estado:** metodología y pruebas; E + A; **ADOPTADO**.
- **Decisión y motivo:** conservar prueba primero para cada comportamiento nuevo de lógica y correcciones; protege programación y estados.
- **Alternativas:** depender solo de pruebas manuales de Windows; insuficiente para límites, retrasos y fallos simulados.
- **Balance:** regresiones reproducibles; esfuerzo inicial para expresar el escenario.
- **Consecuencias:** fallo esperado, implementación mínima, pruebas satisfactorias, refactorización y checks. La existencia de tests no acredita retrospectivamente esta secuencia.
- **Reconsiderar:** cómo verificar cambios exclusivamente visuales o documentales, sin exigir tests que repitan la implementación.

### M-04 — Pruebas multinivel
- **Categoría / origen / estado:** verificación; E + A; **ADAPTADO**.
- **Decisión y motivo:** unitarias de modelo/controlador y estado de presentación, más integración/UI por el script existente.
- **Alternativas:** suites separadas de contratos externos, BD, concurrencia de datos o carga distribuida; no aplicables sin esas fronteras. Seguridad de entradas y estados se comprueba en sus pruebas funcionales.
- **Balance:** cubre reglas y recorrido real; la UI exige escritorio, tiempo y preparación del binario.
- **Consecuencias:** registrar resultados por capa; suspensión requiere T-VER-02. Pruebas de rendimiento solo con una necesidad demostrada.
- **Reconsiderar:** nuevas fronteras, incidentes, concurrencia o garantías.

### P-01 — SOLID-S
- **Categoría / origen / estado:** diseño; E + A; **ADOPTADO**.
- **Decisión y motivo:** módulos con una responsabilidad coherente: reglas, acciones y presentación.
- **Alternativas:** reunir reglas y eventos de Windows en el mismo módulo; dificulta pruebas y localización de cambios.
- **Balance:** aislamiento comprensible; coordinación entre módulos.
- **Consecuencias:** ubicar cada cambio donde reside su regla, sin dividir por tamaño arbitrario.
- **Reconsiderar:** aparición de motivos de cambio independientes dentro de un módulo.

### P-02 — SOLID-O
- **Categoría / origen / estado:** diseño; E + A; **ADAPTADO**.
- **Decisión y motivo:** crear puntos de extensión solo ante variantes reales.
- **Alternativas:** interfaces, fábricas o adaptadores anticipados; descartados por falta de consumidores concretos.
- **Balance:** menos estructura hoy; una variante futura puede necesitar refactorización.
- **Consecuencias:** se permite modificar código estable justificadamente, preservando su contrato y pruebas.
- **Reconsiderar:** varias variantes reales que obliguen a modificar repetidamente la misma lógica.

### P-03 — SOLID-L
- **Categoría / origen / estado:** diseño; E; **NO APLICABLE**.
- **Decisión y motivo:** no exigir jerarquías ni implementaciones sustituibles propias; actualmente no existen esas abstracciones en el diseño.
- **Alternativas:** introducirlas para aplicar el principio; sin necesidad funcional.
- **Balance:** evita estructura artificial; no hay una garantía de sustitución propia que verificar hoy.
- **Consecuencias:** si aparecen implementaciones de un mismo contrato, deberán respetar precondiciones, resultados y errores esperados.
- **Reconsiderar:** incorporación de implementaciones intercambiables reales.

### P-04 — SOLID-I
- **Categoría / origen / estado:** diseño; E + A; **ADAPTADO**.
- **Decisión y motivo:** contratos pequeños entre vista, controlador y modelo, mediante acciones, resultados y estados existentes.
- **Alternativas:** traits adicionales o una interfaz general que reúna operaciones ajenas al consumidor; no justificados.
- **Balance:** dependencias comprensibles; exige cuidar la evolución de los contratos.
- **Consecuencias:** exponer solo operaciones y datos necesarios para cada consumidor.
- **Reconsiderar:** nuevos consumidores con necesidades distintas.

### P-05 — SOLID-D
- **Categoría / origen / estado:** diseño; E + A; **ADOPTADO**.
- **Decisión y motivo:** modelo y controlador independientes de Win32 y del reloj real; recibir tiempo permite pruebas deterministas.
- **Alternativas:** interfaz de reloj adicional; el dato `Duration` ya satisface la necesidad actual.
- **Balance:** simulación sencilla; la frontera debe proporcionar lecturas coherentes.
- **Consecuencias:** mantener acceso al reloj y a Windows en la vista, sin trasladarlos a las reglas.
- **Reconsiderar:** nuevas dependencias externas que requieran sustitución.

### P-06 — KISS
- **Categoría / origen / estado:** diseño; E + A; **ADOPTADO**.
- **Decisión y motivo:** solución más sencilla que cumpla requisitos y controles necesarios.
- **Alternativas:** añadir capas por uniformidad o simplificar omitiendo fallos relevantes; ambas contrarias al objetivo.
- **Balance:** menor mantenimiento; algunas soluciones sencillas deberán evolucionar con requisitos nuevos.
- **Consecuencias:** conservar comprobación de entrega y reintentos aunque impliquen estado adicional.
- **Reconsiderar:** una simplificación impide corrección, seguridad o comprensión.

### P-07 — DRY
- **Categoría / origen / estado:** diseño; E + A; **ADOPTADO**.
- **Decisión y motivo:** una fuente para límites y reglas compartidas; `INTERVALO_VALIDO` y validación/programación comunes.
- **Alternativas:** validaciones independientes al iniciar y editar; favorecen divergencias.
- **Balance:** coherencia; abstraer similitudes accidentales añadiría acoplamiento.
- **Consecuencias:** reutilizar cuando sea la misma regla, sin generadores o frameworks por evitar una repetición pequeña.
- **Reconsiderar:** duplicaciones que empiezan a representar invariantes compartidas.

### P-08 — YAGNI
- **Categoría / origen / estado:** diseño; E + A; **ADOPTADO**.
- **Decisión y motivo:** implementar solo necesidades aprobadas; no hay consumidores actuales de persistencia o servicios.
- **Alternativas:** preparar configuraciones y capas para funciones hipotéticas; descartado para este alcance.
- **Balance:** menor coste y superficie; ampliaciones futuras pueden requerir trabajo nuevo.
- **Consecuencias:** proponer mejoras separadamente y registrarlas antes de implementarlas si se aceptan.
- **Reconsiderar:** requisito nuevo concreto aprobado por el usuario.

### P-09 — SoC
- **Categoría / origen / estado:** separación de responsabilidades; E + A; **ADOPTADO**.
- **Decisión y motivo:** aislar reglas, coordinación y presentación para comprender sus efectos.
- **Alternativas:** mezclar la programación con los mensajes de Win32; complicaría aislamiento y verificación.
- **Balance:** cambios localizables; contratos entre componentes que mantener.
- **Consecuencias:** MVC materializa la separación; no exige más capas.
- **Reconsiderar:** responsabilidad nueva que no encaja en los componentes actuales.

### P-10 — Legibilidad del código
- **Categoría / origen / estado:** calidad; E + A; **ADOPTADO**.
- **Decisión y motivo:** nombres explícitos, flujo comprensible y comentarios con contexto.
- **Alternativas:** comentar cada instrucción o sustituir claridad por explicaciones extensas; descartado.
- **Balance:** facilita mantenimiento; comentarios obsoletos generan confusión.
- **Consecuencias:** explicar casos no evidentes, especialmente reentrada, tiempo y validez de datos Win32.
- **Reconsiderar:** explicaciones que se vuelven redundantes o no coinciden con el comportamiento.

### A-01 — Capas adicionales
- **Categoría / origen / estado:** arquitectura; A; **DESCARTADO** por criterio técnico aprobado en el plan.
- **Decisión y motivo:** no añadir servicios o repositorios sin una responsabilidad necesaria.
- **Alternativas:** arquitectura con capas adicionales frente al MVC actual.
- **Balance:** menos pasos y contratos; una futura persistencia necesitaría definir nuevas fronteras.
- **Consecuencias:** mantener coordinación en el controlador e infraestructura Win32 en la vista.
- **Reconsiderar:** casos de uso o persistencia que requieran una frontera adicional.

### A-02 — Arquitectura hexagonal completa
- **Categoría / origen / estado:** arquitectura; A; **DESCARTADO** por criterio técnico aprobado en el plan.
- **Decisión y motivo:** MVC ya permite probar el dominio sin Windows; no hay varias infraestructuras sustituibles.
- **Alternativas:** puertos y adaptadores explícitos frente a los módulos actuales.
- **Balance:** evita contratos y adaptadores adicionales; no prepara sustituciones hipotéticas.
- **Consecuencias:** conservar independencia del dominio sin implantar una arquitectura completa de puertos.
- **Reconsiderar:** varias interfaces o infraestructuras reales que justifiquen su aislamiento.

### S-01 — Defensa en profundidad de BD
- **Categoría / origen / estado:** persistencia; E + alcance U; **NO APLICABLE**.
- **Decisión y motivo:** no hay datos persistentes ni motor que proteger.
- **Alternativas:** no se evaluó ningún motor; esquema SQL, restricciones, seeds/fixtures, CRUD, migraciones y recuperación carecen de función actual.
- **Balance:** evita mantenimiento de datos innecesario; no ofrece conservación de ajustes.
- **Consecuencias:** no crear esas piezas ni sus suites de pruebas; incorporarlas requiere otro plan con invariantes y garantías por capa.
- **Reconsiderar:** requisito aprobado de persistencia.

### S-02 — Mínimo privilegio y controles aplicables
- **Categoría / origen / estado:** seguridad; E + A; **ADOPTADO**.
- **Decisión y motivo:** usar permisos de usuario normal; las ventanas y temporizadores no requieren elevación.
- **Alternativas:** ejecución elevada sin necesidad, descartada. Autenticación entre cuentas, autorización de servicios y secretos de proveedores son no aplicables sin cuentas o integraciones.
- **Balance:** limita privilegios; operaciones protegidas quedarían fuera de este contrato.
- **Consecuencias:** no solicitar permisos adicionales por rutina; el mensaje visible no se presenta como información privada.
- **Reconsiderar:** necesidad aprobada de otra frontera de confianza o permiso.

### S-03 — Validar antes de mutar estado
- **Categoría / origen / estado:** seguridad y corrección; E + A; **ADOPTADO**.
- **Decisión y motivo:** validar todos los ajustes y comprobar acciones antes de alterar una sesión válida.
- **Alternativas:** confiar exclusivamente en campos y botones de la vista; no protege llamadas al controlador ni edición parcial inválida.
- **Balance:** conserva estado coherente; requiere coordinar validación y aplicación del cambio.
- **Consecuencias:** errores identificables sin cambios parciales; INV-01, INV-02 e INV-06 guían pruebas.
- **Reconsiderar:** nuevas entradas o reglas que cambien las condiciones de aplicación.

### S-04 — Separación UI y persistencia
- **Categoría / origen / estado:** arquitectura y seguridad; E + alcance U; **NO APLICABLE**.
- **Decisión y motivo:** la aplicación no contiene consultas ni conexiones a un motor.
- **Alternativas:** crear una frontera vacía de persistencia; no resuelve una necesidad.
- **Balance:** evita estructura sin consumidor; la futura persistencia requeriría diseño y verificación.
- **Consecuencias:** si se aprueba BD, la UI solicitará operaciones a aplicación → CRUD/repositorio → BD; nunca abrirá conexiones ni ejecutará SQL u ORM directamente.
- **Reconsiderar:** incorporación de datos persistentes.

### Q-01 — Escalabilidad
- **Categoría / origen / estado:** capacidad; A; **ADAPTADO**.
- **Decisión y motivo:** definir la carga como una sesión por instancia, coherente con el uso aprobado.
- **Alternativas:** escalado horizontal, balanceo o gestión de múltiples sesiones internas; sin necesidad actual.
- **Balance:** carga simple y verificable; no promete capacidad agregada de muchas instancias.
- **Consecuencias:** evaluar consumo local antes de ampliar concurrencia; no añadir mecanismos distribuidos.
- **Reconsiderar:** varias sesiones por instancia o uso concurrente con requisitos concretos.

### Q-02 — Rendimiento
- **Categoría / origen / estado:** calidad; A; **ADOPTADO**.
- **Decisión y motivo:** medir antes de optimizar o fijar presupuestos.
- **Alternativas:** objetivos arbitrarios y optimizaciones prematuras; descartados.
- **Balance:** decisiones basadas en evidencia; todavía no permite prometer cifras.
- **Consecuencias:** T-VER-04 conserva las mediciones de retraso, CPU y memoria realizadas, sus condiciones y la incidencia de preparación. PN-03 mantiene pendientes los objetivos numéricos, distintos de esos resultados observados.
- **Reconsiderar:** mediciones o incidencias que justifiquen objetivos y mejoras.

### Q-03 — Reversibilidad
- **Categoría / origen / estado:** evolución; E + A; **ADOPTADO**.
- **Decisión y motivo:** cambios pequeños, diferencias revisables e historial conservado.
- **Alternativas:** sustituciones amplias sin trazabilidad o pérdida de decisiones previas; descartadas.
- **Balance:** facilita recuperación y comprensión; requiere registrar el motivo de los cambios.
- **Consecuencias:** preservar trabajo ajeno; aprobar recuperación para cambios de alto impacto. No hay migraciones de datos que declarar reversibles.
- **Reconsiderar:** operaciones con pérdida de datos o efectos difíciles de deshacer.

### Q-04 — Mantenibilidad
- **Categoría / origen / estado:** calidad; A; **ADOPTADO**.
- **Decisión y motivo:** responsabilidades y flujos localizables por un desarrollador nuevo, sin depender de conversaciones.
- **Alternativas:** conocimiento solo en la memoria del mantenedor; insuficiente para continuidad.
- **Balance:** facilita transferencia; exige actualizar documentación afectada.
- **Consecuencias:** mantener navegación desde README y comentarios útiles en los contratos relevantes.
- **Reconsiderar:** crecimiento que dificulte encontrar información o asignar responsabilidades.

### Q-05 — Gestión de dependencias
- **Categoría / origen / estado:** seguridad y mantenimiento; E + A; **ADOPTADO**.
- **Decisión y motivo:** conservar dependencias justificadas y `Cargo.lock`; revisar cambios según uso y distribución.
- **Alternativas:** añadir bibliotecas o herramientas por rutina; descartado. No se selecciona ahora una herramienta adicional de auditoría.
- **Balance:** menos variación y superficie; requiere revisión al actualizar.
- **Consecuencias:** checks con `--locked`; `--offline` para esta verificación sin descargas. No confundir Clippy con una auditoría de vulnerabilidades.
- **Reconsiderar:** vulnerabilidad conocida, cambio de dependencia o nueva necesidad.

### Q-06 — Documentación y comprensión
- **Categoría / origen / estado:** calidad documental; E + A; **ADOPTADO**.
- **Decisión y motivo:** español, fuentes canónicas, comentarios útiles y documentación idiomática de contratos relevantes.
- **Alternativas:** documentación exhaustiva de funciones triviales o copias completas entre documentos; descartadas.
- **Balance:** comprensión y transferencia; coste de sincronización con el comportamiento.
- **Consecuencias:** actualizar documentos afectados en el mismo cambio y detener conflictos; la política no autoriza editar código fuera de una tarea aprobada.
- **Reconsiderar:** audiencia, idioma, contratos o estructura que cambien necesidades documentales.

### D-03 — Cinco documentos existentes y reglas del agente
- **Categoría / origen / estado:** estructura documental; E + A; **ADOPTADO**.
- **Decisión y motivo:** actualizar `AGENTS.md`, `README.md`, `readme.txt`, `spec.md` y `task.md`, cada uno con el público y autoridad definidos.
- **Alternativas:** `CLAUDE.md` duplicado, `design.md`, registro separado, ADRs y plantillas independientes; descartados por falta de necesidad actual. CI/CD y herramientas nuevas quedan fuera de esta tarea; no se seleccionó una plataforma.
- **Balance:** pocos archivos con funciones concretas; exige mantener el manual coherente con la SPEC sin copiar todo su contenido.
- **Consecuencias:** `AGENTS.md` conserva como máximo 150 líneas e incorpora literalmente los Checks solicitados; el historial de `task.md` permanece.
- **Reconsiderar:** nuevas fronteras, decisiones de alto impacto o herramientas de agente que requieran reglas distintas.

### V-01 — Verificación y evidencia
- **Categoría / origen / estado:** calidad; E + A; **ADOPTADO**.
- **Decisión y motivo:** revisar documentos y ejecutar checks existentes disponibles, declarando resultados reales.
- **Alternativas:** atribuir éxito por lectura, extender una prueba a otra capa o instalar herramientas implícitamente; descartado.
- **Balance:** evidencia reproducible; algunos escenarios requieren entorno y autorización específica.
- **Consecuencias:** registrar resultados satisfactorios, errores, no ejecución y bloqueos en `task.md`; comprobar interfaz cuando se modifique y tratar RF-17 por separado.
- **Reconsiderar:** cambios de fronteras o garantías que necesiten otras comprobaciones.

### PN-01 — Matriz de compatibilidad
- **Categoría / origen / estado:** compatibilidad; información U y evidencia E parciales; **PENDIENTE**.
- **Decisión pendiente y motivo:** concretar versiones y arquitecturas de Windows verificadas, más allá del reporte general de Windows 10 y 11.
- **Alternativas:** no se ha seleccionado una matriz completa; una combinación Windows 10 x64 se verificó en T-VER-03 y no se extrapola a otras.
- **Balance:** las pruebas concretan parte del soporte; siguen faltando Windows 11 y las demás combinaciones que se quieran declarar.
- **Consecuencias:** conservar entorno y garantías realmente probadas en `task.md`; una plataforma adicional requiere aprobación.
- **Resolver:** pruebas representativas y alcance de distribución suficientemente definido.

### PN-02 — Versión mínima del entorno de compilación
- **Categoría / origen / estado:** compatibilidad técnica; evidencia E insuficiente; **PENDIENTE**.
- **Decisión pendiente y motivo:** determinar una versión mínima de Rust y requisitos precisos del entorno, sin confundir versión instalada con mínima soportada.
- **Alternativas:** no se han probado versiones mínimas candidatas.
- **Balance:** evita declarar compatibilidad ficticia; quien compile debe usar un entorno compatible con el proyecto.
- **Consecuencias:** README enlaza el entorno inspeccionado y los resultados. Solo está instalado el canal estable observado; no se ha comprobado una versión mínima candidata.
- **Resolver:** tarea autorizada de compilación y comprobación con el entorno mínimo candidato.

### PN-03 — Objetivos numéricos de rendimiento
- **Categoría / origen / estado:** rendimiento; A identifica información no definida por U; **PENDIENTE**.
- **Decisión pendiente y motivo:** fijar valores solo si las mediciones y necesidades lo justifican.
- **Alternativas:** ningún presupuesto concreto evaluado; no inventar CPU, memoria, latencia o longitud máxima propia del mensaje.
- **Balance:** evita optimización arbitraria; no ofrece garantías numéricas de consumo o entrega.
- **Consecuencias:** Q-02 guía las mediciones; T-VER-04 ya contiene una línea base exploratoria. Los objetivos siguen pendientes de una necesidad y aprobación específicas.
- **Resolver:** datos representativos y necesidad aprobada de un objetivo.

## Historial y conservación de decisiones

| Momento | Hecho y efecto |
|---|---|
| Antecedentes del repositorio | `task.md` ya contenía un plan aprobado y una refactorización a MVC; `AGENTS.md` establecía principios y TDD. Se conservan como antecedentes, sin inventar sus fechas ni resultados históricos. |
| Diagnóstico por lectura | Se identificaron MVC, pruebas, dependencias y ausencia de persistencia. Nivel 1 se consideró provisionalmente, pendiente de destinatarios e impacto. |
| Entrevista | El usuario confirmó uso individual abierto a quien lo necesite, mantenimiento propio y pruebas comunicadas en Windows 10 y 11. |
| Decisión R-03 | El usuario respondió «la 1» a contar el tiempo suspendido; se conserva como alternativa no elegida la pausa de la cuenta. |
| Decisión R-04 | El usuario respondió «haz lo recomendado» al alcance de consolidación; no autorizó por ello una ampliación funcional. |
| Aprobación final, 2026-12-30 | Tras presentar clasificación, registro, contenido, cinco archivos y verificaciones, el usuario respondió «si, adelante». Se ratificaron las recomendaciones de este registro y la permanencia de los datos pendientes. |
| Verificación posterior, 2026-12-30 | El usuario aprobó el plan de pruebas y coordinó dos suspensiones S3 mediante solicitudes directas autorizadas. Se registraron resultados de interfaz, S3, consumo e identidad del ejecutable, una incidencia de preparación y los bloqueos de entorno en `task.md`. No cambia la política R-03 ni convierte los casos no ejecutados en satisfactorios. |

No hubo una recomendación expresamente rechazada por el usuario: eligió las opciones recomendadas. Las alternativas de pausa y ampliación no fueron elegidas; los descartes arquitectónicos y documentales nacieron del criterio técnico del agente y fueron ratificados con el plan.

Cuando una decisión cambie, conservar esta entrada o su versión histórica, identificar cuál sustituye la nueva, registrar origen, aprobación y motivo, y actualizar referencias y documentos afectados. Una recomendación nueva queda **PENDIENTE** hasta su aceptación; un registro aceptado no convierte una prueba pendiente en resultado satisfactorio.
