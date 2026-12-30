# Temporizador para Windows

Aplicación local para recordatorios generales: elige un intervalo de **1 a 100 000 minutos** y un mensaje. Por ejemplo, con `25` y «Descansa la vista», el aviso aparece cada 25 minutos por encima de las ventanas normales de Windows, incluso con el temporizador minimizado.

La ventana principal muestra el tiempo restante. Puedes cambiar el mensaje sin alterar la cuenta, cambiar el intervalo para empezar una cuenta nueva o cancelar. Cada instancia mantiene una sesión; al cerrar se pierde su configuración.

Está destinada al uso individual y puede utilizarla quien la necesite. El mantenimiento está a cargo del propietario del proyecto.

## Compatibilidad y requisitos

- Plataforma prevista: **Windows 10 y Windows 11**. Se verificaron interfaz, suspensión S3 y mediciones en Windows 10 IoT Enterprise LTSC de 64 bits, compilación 19044. Para Windows 11 se conserva el reporte del usuario, sin ejecución del agente en ese sistema. Consulta los [resultados y límites](task.md#verificación-funcional-y-mediciones).
- Para usar un ejecutable ya compilado no necesitas Rust.
- Para compilar: Rust y Cargo con soporte para la edición 2024 y herramientas de compilación de Windows compatibles con el destino elegido. El destino MSVC necesita enlazador y Windows SDK.
- Para las comprobaciones: `rustfmt`, Clippy y PowerShell; la prueba de interfaz requiere una sesión de escritorio de Windows.
- El entorno inspeccionado y las versiones de las herramientas figuran en `task.md`. La versión mínima de Rust y la matriz completa de arquitecturas de Windows están pendientes de determinar.

El proyecto utiliza Rust y la API Win32 mediante `windows-sys`. Los ajustes se introducen en la ventana: no hay BD, servicios externos ni archivos de configuración de la aplicación.

## Compilar y ejecutar

Con el entorno preparado, abre PowerShell en la carpeta del proyecto:

```powershell
powershell.exe -NoProfile -File .\actualizar-ejecutable.ps1
.\temporizador.exe
```

El script ejecuta las pruebas unitarias, compila en modo `release` y actualiza la copia de la raíz después de completar ambas tareas. Copia primero a un temporal y reemplaza el destino cuando la copia está completa. Si Windows impide reemplazar un ejecutable abierto, ciérralo y vuelve a intentarlo.

Para compilar y ejecutar directamente la copia de Cargo:

```powershell
cargo build --release --locked
.\target\release\temporizador.exe
```

`cargo build` no actualiza por sí solo `.\temporizador.exe`. Git excluye los ejecutables y `target`; los comandos de compilación pueden resolver dependencias mediante Cargo.

## Pruebas

Comprobaciones sin descargas, utilizando dependencias ya disponibles localmente:

```powershell
cargo test --locked --offline
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
```

Si falta una dependencia local, la modalidad `--offline` no podrá completarse. La preparación del entorno debe resolverse antes de atribuir un resultado satisfactorio a la comprobación; los agentes se rigen por [AGENTS.md](AGENTS.md).

Las pruebas unitarias están junto a los módulos que comprueban. Simulan tiempo y fallos, sin esperar minutos reales. Los escenarios protegidos se relacionan con las invariantes en [spec.md](spec.md#invariantes-y-criterios-de-aceptación).

Para comprobar la interfaz, compila primero el ejecutable de `release` desde el código que quieres verificar y ejecuta desde una sesión de escritorio de Windows:

```powershell
powershell.exe -NoProfile -File .\tests\interfaz_windows.ps1
```

La prueba usa `target\release\temporizador.exe`, abre una ventana de referencia y espera un minuto real. Comprueba validación, cuenta, edición, aviso con la principal minimizada, cancelación y cierre. No acredita suspensión/hibernación ni comprueba la copia del ejecutable en la raíz.

Las comprobaciones adicionales de S3, mensajes largos, consumo e identidad del ejecutable fueron ensayos puntuales; su método y resultados están en `task.md`. No se añadieron al script anterior. Allí también se conserva un fallo inicial de preparación del ensayo prolongado, no reproducido en el diagnóstico ni en la repetición.

## Límites y estado de verificación

- Los avisos requieren la aplicación abierta; no se guardan ajustes ni historial.
- El aviso puede no superponerse al escritorio protegido del control de cuentas de usuario (UAC), a la pantalla de bloqueo o a pantalla completa exclusiva. Windows también puede limitar el foco.
- El texto se muestra en el escritorio; no es un canal privado.
- **Suspensión/hibernación:** el requisito aprobado es contar ese tiempo, mostrar un único aviso vencido al volver y conservar la frecuencia. Se verificaron dos suspensiones S3 reales en el entorno Windows 10 indicado. La hibernación está pendiente porque está desactivada en ese equipo; consulta [RF-17](spec.md#suspensión-e-hibernación).
- El alcance no incluye usos críticos que exijan entrega puntual garantizada.

## Organización y documentación

```text
src/
  main.rs          Entrada y comunicación de errores.
  temporizador.rs  Modelo: validación, sesión y programación.
  controlador.rs   Acciones y coordinación del modelo.
  interfaz.rs      Vista, reloj real y API de Windows.
tests/
  interfaz_windows.ps1
actualizar-ejecutable.ps1
Cargo.toml
Cargo.lock
```

La vista depende del controlador y este del modelo. El modelo recibe tiempo transcurrido y no depende de Win32. La explicación de componentes y flujos está en [spec.md](spec.md#diseño-técnico).

| Documento | Uso |
|---|---|
| [readme.txt](readme.txt) | Manual del usuario del ejecutable. |
| [spec.md](spec.md) | Requisitos, alcance, arquitectura y registro canónico de decisiones y principios. |
| [task.md](task.md) | Plan histórico, tareas, entorno, evidencias y verificaciones pendientes. |
| [AGENTS.md](AGENTS.md) | Reglas de trabajo, autorización, comentarios y checks del agente. |

Para mantener el proyecto, comienza por la SPEC y su registro. Los cambios de reglas o arquitectura deben actualizar sus fuentes y pruebas dentro de un alcance aprobado; una discrepancia documental requiere aclaración.
