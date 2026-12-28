# Plan de implementación — aprobado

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
