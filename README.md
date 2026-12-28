# Temporizador para Windows

Temporizador de escritorio en Rust. Elige un intervalo de **1 a 100 000 minutos** y un mensaje. Por ejemplo, con `25` y «Descansa la vista», el aviso aparece cada 25 minutos por encima de las ventanas normales de Windows, incluso con el temporizador minimizado.

La ventana principal muestra el tiempo restante. Puedes cambiar el mensaje sin alterar la cuenta, cambiar el intervalo para empezar una cuenta nueva o cancelar los avisos.

## Compilar y ejecutar

Con Rust y Cargo configurados para Windows, abre PowerShell en la carpeta del proyecto:

```powershell
powershell.exe -NoProfile -File .\actualizar-ejecutable.ps1
.\temporizador.exe
```

El script ejecuta las pruebas unitarias, compila en modo `release` y deja el ejecutable en la carpeta principal. Git no incluye los archivos generados ni el ejecutable.

## Pruebas

```powershell
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
```

Para comprobar la interfaz, compila primero el ejecutable y ejecuta el siguiente comando desde una sesión de escritorio de Windows. La prueba espera un minuto real para verificar el aviso.

```powershell
powershell.exe -NoProfile -File .\tests\interfaz_windows.ps1
```

## Código y documentación

- [Modelo](src/temporizador.rs): validación, cuenta regresiva y programación de avisos.
- [Controlador](src/controlador.rs): gestión de las acciones del usuario.
- [Vista](src/interfaz.rs): interfaz nativa de Windows.
- [Manual de uso](readme.txt) · [Especificación](spec.md) · [Plan de trabajo](task.md)
