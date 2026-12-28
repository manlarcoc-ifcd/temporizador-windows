// En Windows se inicia como aplicación de escritorio, sin abrir una consola adicional.
#![cfg_attr(windows, windows_subsystem = "windows")]

// El controlador y el modelo también se compilan durante las pruebas en otros sistemas.
// La vista usa Win32, así que solo se incluye al compilar para Windows.
#[cfg(any(windows, test))]
mod controlador;
#[cfg(windows)]
mod interfaz;
#[cfg(any(windows, test))]
mod temporizador;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    // La vista prepara las ventanas y mantiene la aplicación abierta hasta que el usuario
    // la cierra. Aquí solo decidimos cómo comunicar el resultado al sistema operativo.
    match interfaz::ejecutar() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            // Como no hay consola, mostramos el error de inicio o ejecución en una ventana.
            interfaz::mostrar_error(&error);
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn main() {
    // El proyecto puede compilarse en otro sistema, pero la interfaz de escritorio es de Windows.
    eprintln!("La aplicación de escritorio requiere Windows.");
}
