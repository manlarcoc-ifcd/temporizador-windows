// Vista MVC para Windows: construye las ventanas, traduce los mensajes de Win32 en acciones
// y representa las respuestas del controlador. El cálculo de los avisos vive en el modelo.
//
// `windows-sys` expone directamente las funciones de Windows. Las llamadas van en bloques
// `unsafe` porque Rust no puede comprobar los contratos de esa API: la validez de los
// identificadores de ventana, los punteros y el tamaño de los búferes.

use crate::controlador::{
    Accion, Actualizacion, Controlador, ErrorDeEntrada, EstadoAviso, INTERVALO_VALIDO,
};
use std::cell::RefCell;
use std::io;
use std::ptr::null_mut;
use std::time::Instant;
use windows_sys::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    COLOR_BTNFACE, DEFAULT_GUI_FONT, GetMonitorInfoW, GetStockObject, HBRUSH,
    MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::{core::PCWSTR, w};

// Win32 incluye estos identificadores en los mensajes para indicar qué botón o reloj los envió.
const ID_RELOJ: usize = 1;
const ID_INICIAR: u16 = 101;
const ID_APLICAR: u16 = 102;
const ID_CANCELAR: u16 = 103;
const ID_CERRAR_AVISO: u16 = 104;
// Compartimos el borde y las opciones de desplazamiento entre los campos que los necesitan.
// `WS_TABSTOP` permite recorrer los controles interactivos con Tab.
const BORDE: WINDOW_EX_STYLE = WS_EX_CLIENTEDGE;
const ESTILO_MULTILINEA: WINDOW_STYLE =
    ES_MULTILINE as u32 | ES_AUTOVSCROLL as u32 | WS_VSCROLL | WS_TABSTOP;

thread_local! {
    // Win32 entrega los mensajes de estas ventanas en el mismo hilo que las crea. Por eso
    // podemos compartir los datos entre sus funciones de respuesta sin un bloqueo entre hilos.
    // RefCell permite prestar o modificar el estado en cada llamada; Option cubre el momento
    // anterior a la inicialización y el posterior a la destrucción de la ventana.
    static APLICACION: RefCell<Option<Aplicacion>> = const { RefCell::new(None) };
}

// Une las tres piezas en el hilo de la interfaz: controlador, reloj real y controles visibles.
struct Aplicacion {
    controlador: Controlador,
    reloj: Instant,
    controles: Controles,
    actualizacion_cuenta: ActualizacionCuenta,
}

#[derive(Default)]
struct ActualizacionCuenta {
    // Recordamos solo el texto confirmado para no escribirlo de nuevo en cada pulso.
    ultimo_mostrado: Option<EstadoAviso>,
    en_curso: bool,
}

impl ActualizacionCuenta {
    fn comenzar(&mut self, estado: EstadoAviso) -> bool {
        // Una llamada a Win32 puede despachar otro evento antes de terminar. Dejamos
        // que el siguiente pulso vuelva a consultar el estado si llegó otro evento.
        if self.en_curso || self.ultimo_mostrado == Some(estado) {
            return false;
        }
        self.en_curso = true;
        true
    }

    fn terminar(&mut self, estado: EstadoAviso, mostrado: bool) {
        // Si Windows rechazó la escritura, el próximo pulso debe reintentar incluso
        // si el estado sigue siendo el mismo, como ocurre con un error persistente.
        self.ultimo_mostrado = mostrado.then_some(estado);
        self.en_curso = false;
    }
}

// HWND es un identificador de Windows. La estructura guarda esos identificadores para
// actualizar los controles posteriormente; copiarla no crea ventanas nuevas.
#[derive(Clone, Copy)]
struct Controles {
    principal: HWND,
    intervalo: HWND,
    mensaje: HWND,
    iniciar: HWND,
    aplicar: HWND,
    cancelar: HWND,
    estado: HWND,
    cuenta: HWND,
    aviso: HWND,
    texto_aviso: HWND,
    cerrar_aviso: HWND,
}

pub fn ejecutar() -> io::Result<()> {
    // Pedimos el identificador del ejecutable actual para registrar sus clases de ventana.
    // Los errores se devuelven a main para que pueda mostrarlos al usuario.
    let instancia = unsafe { GetModuleHandleW(std::ptr::null()) };
    if instancia.is_null() {
        return Err(io::Error::last_os_error());
    }

    // Una clase de Win32 asocia un tipo de ventana con la función que recibe sus mensajes.
    // `w!` produce texto UTF-16 terminado en cero, como esperan las funciones Win32 con sufijo W.
    let clase_principal = w!("TemporizadorRustPrincipal");
    let clase_aviso = w!("TemporizadorRustAviso");
    registrar_clase(instancia, clase_principal, Some(mensajes_principal))?;
    registrar_clase(instancia, clase_aviso, Some(mensajes_aviso))?;

    // Ambas ventanas se crean ocultas para preparar los controles antes de mostrarlos.
    // La principal tiene título, menú de sistema y botón para minimizar, con tamaño fijo.
    let ventana = crear_ventana(
        instancia,
        clase_principal,
        w!("Temporizador"),
        WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
        0,
        [484, 300],
    )?;
    // Sin ventana propietaria, el aviso puede seguir visible al minimizar la principal.
    // TOOLWINDOW evita que el aviso tenga otro botón en la barra de tareas y TOPMOST
    // lo coloca por encima de las ventanas normales del escritorio.
    let aviso = crear_ventana(
        instancia,
        clase_aviso,
        w!("Aviso del temporizador"),
        WS_POPUP | WS_CAPTION | WS_SYSMENU,
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        [440, 186],
    )?;
    let controles = Controles::crear(ventana, aviso)?;

    // Pedimos un WM_TIMER aproximadamente cada 200 ms. Es una oportunidad para comprobar
    // el vencimiento, no la medida del tiempo: si Windows se retrasa, manda el reloj Instant.
    if unsafe { SetTimer(ventana, ID_RELOJ, 200, None) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // Instant mide tiempo transcurrido y no depende de la hora que muestre Windows.
    // Guardamos todo antes de mostrar la ventana, pues mostrarla puede generar mensajes.
    APLICACION.with_borrow_mut(|aplicacion| {
        *aplicacion = Some(Aplicacion {
            controlador: Controlador::default(),
            reloj: Instant::now(),
            controles,
            actualizacion_cuenta: ActualizacionCuenta::default(),
        });
    });

    // La aplicación empieza detenida y deja el cursor en el primer campo para poder escribir.
    controles.actualizar_botones(false);
    actualizar_cuenta();
    unsafe {
        ShowWindow(ventana, SW_SHOWNORMAL);
        SetFocus(controles.intervalo);
    }
    bucle_de_mensajes(ventana, aviso)
}

fn registrar_clase(instancia: HINSTANCE, clase: PCWSTR, mensajes: WNDPROC) -> io::Result<()> {
    let definicion = WNDCLASSW {
        hInstance: instancia,
        // Los recursos estándar de Windows dan cursor e icono sin empaquetar archivos extra.
        hCursor: unsafe { LoadCursorW(null_mut(), IDC_ARROW) },
        hIcon: unsafe { LoadIconW(null_mut(), IDI_APPLICATION) },
        // Win32 interpreta un color del sistema más uno como un fondo del tema de Windows.
        hbrBackground: (COLOR_BTNFACE + 1) as HBRUSH,
        lpfnWndProc: mensajes,
        lpszClassName: clase,
        ..Default::default()
    };
    // Un registro fallido impide crear esa clase de ventana; propagamos el error de Windows.
    if unsafe { RegisterClassW(&definicion) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn crear_ventana(
    instancia: HINSTANCE,
    clase: PCWSTR,
    titulo: PCWSTR,
    estilo: WINDOW_STYLE,
    estilo_extra: WINDOW_EX_STYLE,
    [ancho, alto]: [i32; 2],
) -> io::Result<HWND> {
    let mut area = RECT {
        right: ancho,
        bottom: alto,
        ..Default::default()
    };
    // El ancho y el alto describen el área del contenido. Ajustamos el rectángulo para
    // que la barra de título y los bordes no resten espacio a los controles.
    if unsafe { AdjustWindowRectEx(&mut area, estilo, 0, estilo_extra) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // Se trata de una ventana independiente: los argumentos nulos indican que no tiene
    // propietaria ni menú asociado. La posición del aviso se decide cuando se muestra.
    let ventana = unsafe {
        CreateWindowExW(
            estilo_extra,
            clase,
            titulo,
            estilo,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            area.right - area.left,
            area.bottom - area.top,
            null_mut(),
            null_mut(),
            instancia,
            std::ptr::null(),
        )
    };
    if ventana.is_null() {
        return Err(io::Error::last_os_error());
    }
    Ok(ventana)
}

fn crear_control(
    padre: HWND,
    clase: PCWSTR,
    texto: PCWSTR,
    estilo: WINDOW_STYLE,
    estilo_extra: WINDOW_EX_STYLE,
    [x, y, ancho, alto]: [i32; 4],
    id: u16,
) -> io::Result<HWND> {
    // Los controles nativos son ventanas hijas. Su posición es relativa a la ventana
    // padre, y Win32 usa el parámetro de menú para guardar el ID cuando son controles hijos.
    let control = unsafe {
        CreateWindowExW(
            estilo_extra,
            clase,
            texto,
            estilo | WS_CHILD | WS_VISIBLE,
            x,
            y,
            ancho,
            alto,
            padre,
            id as HMENU,
            null_mut(),
            std::ptr::null(),
        )
    };
    if control.is_null() {
        return Err(io::Error::last_os_error());
    }

    // Usamos la fuente de interfaz de Windows también en los controles creados a mano.
    // Windows es dueño de la fuente; el control recibe el identificador mediante WM_SETFONT.
    unsafe {
        SendMessageW(
            control,
            WM_SETFONT,
            GetStockObject(DEFAULT_GUI_FONT) as WPARAM,
            0,
        );
    }
    Ok(control)
}

impl Controles {
    fn crear(ventana: HWND, aviso: HWND) -> io::Result<Self> {
        // Ordenamos los controles como se usan: pregunta, campo correspondiente y acciones.
        // En cada bloque de coordenadas, los valores son [x, y, ancho, alto].
        let pregunta_intervalo = texto_win32(&format!(
            "¿Cada cuántos minutos quieres recibir un aviso? ({} a {})",
            INTERVALO_VALIDO.start(),
            INTERVALO_VALIDO.end()
        ));
        crear_control(
            ventana,
            w!("STATIC"),
            pregunta_intervalo.as_ptr(),
            0,
            0,
            [20, 20, 444, 18],
            0,
        )?;
        // El campo de minutos admite una sola línea. La validación queda en el modelo para
        // que se aplique igual si el valor se escribe, se pega o se cambia durante una sesión.
        let intervalo = crear_control(
            ventana,
            w!("EDIT"),
            w!(""),
            WS_TABSTOP | ES_AUTOHSCROLL as u32,
            BORDE,
            [20, 42, 110, 26],
            0,
        )?;
        crear_control(
            ventana,
            w!("STATIC"),
            w!("¿Qué mensaje quieres que se muestre?"),
            0,
            0,
            [20, 84, 444, 18],
            0,
        )?;
        // El mensaje admite varias líneas. ES_WANTRETURN permite insertar saltos con Intro.
        let mensaje = crear_control(
            ventana,
            w!("EDIT"),
            w!(""),
            ESTILO_MULTILINEA | ES_WANTRETURN as u32,
            BORDE,
            [20, 106, 444, 64],
            0,
        )?;
        // Reutilizamos los mismos estilos para todos los botones, incluido el del aviso.
        let boton = |padre, texto, area, id| {
            crear_control(padre, w!("BUTTON"), texto, WS_TABSTOP, 0, area, id)
        };
        let iniciar = boton(ventana, w!("Iniciar"), [20, 186, 92, 28], ID_INICIAR)?;
        let aplicar = boton(
            ventana,
            w!("Aplicar cambios"),
            [122, 186, 122, 28],
            ID_APLICAR,
        )?;
        let cancelar = boton(ventana, w!("Cancelar"), [254, 186, 92, 28], ID_CANCELAR)?;
        // Una etiqueta fija muestra instrucciones, estado o errores sin abrir otro cuadro.
        let estado = crear_control(
            ventana,
            w!("STATIC"),
            w!("Introduce el intervalo y el mensaje para empezar."),
            0,
            0,
            [20, 228, 444, 32],
            0,
        )?;
        // La cuenta tiene su propia etiqueta para no sobrescribir errores de validación.
        let cuenta = crear_control(ventana, w!("STATIC"), w!(""), 0, 0, [20, 266, 444, 20], 0)?;

        // El campo de solo lectura permite recorrer y copiar incluso mensajes largos.
        let texto_aviso = crear_control(
            aviso,
            w!("EDIT"),
            w!(""),
            ESTILO_MULTILINEA | ES_READONLY as u32,
            BORDE,
            [18, 18, 404, 100],
            0,
        )?;
        let cerrar_aviso = boton(aviso, w!("Cerrar"), [330, 134, 92, 28], ID_CERRAR_AVISO)?;

        // Conservamos los controles que hay que consultar o actualizar tras crear las ventanas.
        Ok(Self {
            principal: ventana,
            intervalo,
            mensaje,
            iniciar,
            aplicar,
            cancelar,
            estado,
            cuenta,
            aviso,
            texto_aviso,
            cerrar_aviso,
        })
    }

    fn actualizar_botones(self, en_marcha: bool) {
        // Sin sesión solo se puede iniciar. En marcha se puede editar o cancelar,
        // y desactivamos Iniciar para evitar reemplazar la sesión por accidente.
        unsafe {
            EnableWindow(self.iniciar, i32::from(!en_marcha));
            EnableWindow(self.aplicar, i32::from(en_marcha));
            EnableWindow(self.cancelar, i32::from(en_marcha));
        }
    }

    fn actualizar(self, actualizacion: Actualizacion) -> Option<bool> {
        // La vista traduce la respuesta del controlador a texto, botones y foco de Windows.
        match actualizacion {
            Actualizacion::EnMarcha { minutos, iniciado } => {
                let unidad = if minutos == 1 { "minuto" } else { "minutos" };
                escribir_texto(
                    self.estado,
                    &format!("En marcha: un aviso cada {minutos} {unidad}."),
                );
                self.actualizar_botones(true);
                // Cambiamos el foco solo al iniciar: al editar, dejamos al usuario donde estaba.
                if iniciado {
                    unsafe { SetFocus(self.aplicar) };
                }
            }
            Actualizacion::EntradaInvalida(error) => {
                // Señalamos el campo concreto y le damos el foco para corregirlo enseguida.
                let (campo, texto) = match error {
                    ErrorDeEntrada::Intervalo => (
                        self.intervalo,
                        format!(
                            "Introduce un único número entero entre {} y {}.",
                            INTERVALO_VALIDO.start(),
                            INTERVALO_VALIDO.end()
                        ),
                    ),
                    ErrorDeEntrada::Mensaje => {
                        (self.mensaje, "Escribe un mensaje para el aviso.".to_owned())
                    }
                };
                escribir_texto(self.estado, &texto);
                unsafe { SetFocus(campo) };
            }
            Actualizacion::Cancelado => {
                // El modelo ya está detenido; ahora dejamos la interfaz lista para un nuevo inicio.
                self.ocultar_aviso();
                escribir_texto(
                    self.estado,
                    "Temporizador cancelado. Puedes iniciar otra sesión.",
                );
                self.actualizar_botones(false);
                unsafe { SetFocus(self.intervalo) };
            }
            // Solo la presentación de un aviso devuelve un resultado que debe confirmarse.
            Actualizacion::MostrarAviso(mensaje) => return Some(self.mostrar_aviso(&mensaje)),
            Actualizacion::OcultarAviso => self.ocultar_aviso(),
        }
        None
    }

    fn mostrar_aviso(self, mensaje: &str) -> bool {
        // Actualizamos la ventana existente antes de mostrarla para evitar abrir una por aviso.
        // Si Windows rechaza el texto, no debemos mostrar un mensaje que quedó de otro aviso.
        if !escribir_texto(self.texto_aviso, mensaje) {
            return false;
        }
        let posicion = centro_del_aviso(self.aviso);
        // Si no hay una posición calculada, los ceros son irrelevantes: SWP_NOMOVE evita
        // que Windows los interprete como una orden para mover la ventana.
        let (x, y, mover) = match posicion {
            Some((x, y)) => (x, y, 0),
            None => (0, 0, SWP_NOMOVE),
        };

        unsafe {
            // Colocamos y mostramos el aviso por encima de las ventanas normales sin cambiar
            // su tamaño ni pedir el foco; la posición y el foco son decisiones separadas.
            if SetWindowPos(
                self.aviso,
                HWND_TOPMOST,
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW | mover,
            ) == 0
            {
                return false;
            }
            // No pedimos el foco si la ventana principal está minimizada, para mantenerla así.
            // En los demás casos intentamos activar el aviso; si Windows lo acepta,
            // dejamos el foco en Cerrar para que se pueda descartar con el teclado.
            if IsIconic(self.principal) == 0 && SetForegroundWindow(self.aviso) != 0 {
                SetFocus(self.cerrar_aviso);
            }
        }
        // No tener el foco no es un fallo: el aviso ya quedó visible sobre las otras ventanas.
        true
    }

    fn mostrar_cuenta(self, estado: EstadoAviso) -> bool {
        // La vista solo da formato al estado que recibe; el modelo decide cuándo vence.
        match estado {
            EstadoAviso::Detenido => escribir_texto(self.cuenta, "Próximo aviso: —"),
            EstadoAviso::EnCuenta { segundos_restantes } => {
                let minutos = segundos_restantes / 60;
                let segundos = segundos_restantes % 60;
                escribir_texto(
                    self.cuenta,
                    &format!("Próximo aviso en {minutos:02}:{segundos:02}"),
                )
            }
            EstadoAviso::Pendiente { error_persistente } => {
                let texto = if error_persistente {
                    "Windows no pudo mostrar el aviso. Reintentando…"
                } else {
                    "Próximo aviso: pendiente"
                };
                escribir_texto(self.cuenta, texto)
            }
        }
    }

    fn ocultar_aviso(self) {
        // Ocultar mantiene los controles disponibles para el siguiente vencimiento.
        unsafe { ShowWindow(self.aviso, SW_HIDE) };
    }
}

fn centro_del_aviso(aviso: HWND) -> Option<(i32, i32)> {
    let mut area = RECT::default();
    let mut monitor = MONITORINFO {
        // La API exige el tamaño de la estructura para saber cómo rellenarla.
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        // Colocamos un aviso nuevo en la pantalla que se está usando; no movemos uno ya visible.
        if IsWindowVisible(aviso) != 0 || GetWindowRect(aviso, &mut area) == 0 {
            return None;
        }
        // Usamos el monitor de la ventana activa, o el principal si no se puede identificar.
        let activo = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY);
        if GetMonitorInfoW(activo, &mut monitor) == 0 {
            return None;
        }
    }

    // El área de trabajo descuenta elementos como la barra de tareas. Centramos el aviso
    // si cabe y, si falta espacio, lo alineamos con el borde superior o izquierdo.
    let trabajo = monitor.rcWork;
    let ancho = area.right - area.left;
    let alto = area.bottom - area.top;
    Some((
        trabajo.left + (trabajo.right - trabajo.left - ancho).max(0) / 2,
        trabajo.top + (trabajo.bottom - trabajo.top - alto).max(0) / 2,
    ))
}

fn leer_texto(control: HWND) -> String {
    // Usamos las funciones W de Win32 para conservar acentos, emojis y otros caracteres.
    // Reservamos un elemento adicional para el cero final. Solo convertimos lo que
    // Windows copió, sin incluir ese terminador, del UTF-16 de Windows al UTF-8 de Rust.
    let longitud = unsafe { GetWindowTextLengthW(control) };
    let mut texto = vec![0; longitud as usize + 1];
    let copiados = unsafe { GetWindowTextW(control, texto.as_mut_ptr(), longitud + 1) };
    String::from_utf16_lossy(&texto[..copiados as usize])
}

fn texto_win32(texto: &str) -> Vec<u16> {
    // Los textos dinámicos siguen el mismo formato UTF-16 terminado en cero que `w!`.
    texto.encode_utf16().chain([0]).collect()
}

fn escribir_texto(control: HWND, texto: &str) -> bool {
    let texto = texto_win32(texto);
    // El búfer se mantiene vivo durante la llamada. Windows devuelve cero si no pudo asignarlo.
    unsafe { SetWindowTextW(control, texto.as_ptr()) != 0 }
}

fn procesar_accion(accion: Accion<'_>) {
    // Aunque un pulso no emita un aviso, puede cambiar el segundo que muestra la cuenta.
    let respuesta = APLICACION.with_borrow_mut(|app| {
        let app = app.as_mut()?;
        let actualizacion = app.controlador.procesar(accion, app.reloj.elapsed());
        Some((app.controles, actualizacion))
    });

    // Soltamos el préstamo antes de tocar los controles: una llamada a Windows puede enviar
    // otro mensaje inmediatamente y ese mensaje podría necesitar prestar el mismo estado.
    let Some((controles, actualizacion)) = respuesta else {
        return;
    };
    if let Some(mostrado) =
        actualizacion.and_then(|actualizacion| controles.actualizar(actualizacion))
    {
        APLICACION.with_borrow_mut(|app| {
            if let Some(app) = app.as_mut() {
                app.controlador
                    .terminar_aviso(mostrado, app.reloj.elapsed());
            }
        });
    }
    // Consultar después de mostrar evita que la cuenta indique «pendiente» si el
    // aviso ya se entregó, y hace que el mensaje de reintento desaparezca al recuperarse.
    actualizar_cuenta();
}

fn actualizar_cuenta() {
    let escritura = APLICACION.with_borrow_mut(|app| {
        let app = app.as_mut()?;
        let estado = app.controlador.estado_aviso(app.reloj.elapsed());
        if !app.actualizacion_cuenta.comenzar(estado) {
            return None;
        }
        Some((app.controles, estado))
    });

    if let Some((controles, estado)) = escritura {
        // Como la escritura puede despachar un mensaje, no prestamos el estado de
        // la aplicación durante la llamada a Windows. Guardamos el resultado al volver.
        let mostrado = controles.mostrar_cuenta(estado);
        APLICACION.with_borrow_mut(|app| {
            if let Some(app) = app.as_mut() {
                app.actualizacion_cuenta.terminar(estado, mostrado);
            }
        });
    }
}

fn procesar_boton(id: u16) {
    match id {
        ID_INICIAR | ID_APLICAR => {
            // Ambos botones toman una copia del formulario en el momento de pulsarlos.
            // Escribir en un campo no se convierte en una acción hasta que se confirma.
            let controles = APLICACION.with_borrow(|app| app.as_ref().map(|app| app.controles));
            let Some(controles) = controles else {
                return;
            };
            let minutos = leer_texto(controles.intervalo);
            let mensaje = leer_texto(controles.mensaje);
            let accion = if id == ID_INICIAR {
                Accion::Iniciar {
                    minutos: &minutos,
                    mensaje: &mensaje,
                }
            } else {
                Accion::AplicarCambios {
                    minutos: &minutos,
                    mensaje: &mensaje,
                }
            };
            procesar_accion(accion);
        }
        ID_CANCELAR => procesar_accion(Accion::Cancelar),
        _ => {}
    }
}

// Win32 llama a estas funciones con su convención `extern "system"`. El código de mensaje
// indica qué ocurrió y WPARAM/LPARAM contienen detalles que dependen del tipo de mensaje.
extern "system" fn mensajes_principal(
    ventana: HWND,
    mensaje: u32,
    parametro: WPARAM,
    datos: LPARAM,
) -> LRESULT {
    match mensaje {
        // En WM_COMMAND, la parte alta de WPARAM indica la notificación y la baja el ID.
        // Filtramos BN_CLICKED para no confundir un cambio de un campo con un clic.
        WM_COMMAND if (parametro >> 16) as u32 == BN_CLICKED => {
            procesar_boton(parametro as u16);
            0
        }
        WM_TIMER if parametro == ID_RELOJ => {
            procesar_accion(Accion::Pulso);
            0
        }
        WM_DESTROY => {
            // Retiramos el estado, detenemos el reloj y destruimos el aviso independiente.
            // PostQuitMessage indica al bucle de mensajes que debe terminar.
            let aplicacion = APLICACION.with_borrow_mut(Option::take);
            unsafe {
                KillTimer(ventana, ID_RELOJ);
                if let Some(aplicacion) = aplicacion {
                    DestroyWindow(aplicacion.controles.aviso);
                }
                PostQuitMessage(0);
            }
            0
        }
        // Windows conserva el comportamiento normal para los mensajes que no personalizamos.
        _ => unsafe { DefWindowProcW(ventana, mensaje, parametro, datos) },
    }
}

extern "system" fn mensajes_aviso(
    ventana: HWND,
    mensaje: u32,
    parametro: WPARAM,
    datos: LPARAM,
) -> LRESULT {
    // La X del aviso y el botón Cerrar son la misma acción: ocultar sin cancelar la sesión.
    if mensaje == WM_CLOSE || (mensaje == WM_COMMAND && parametro == usize::from(ID_CERRAR_AVISO)) {
        procesar_accion(Accion::CerrarAviso);
        0
    } else {
        unsafe { DefWindowProcW(ventana, mensaje, parametro, datos) }
    }
}

fn bucle_de_mensajes(ventana: HWND, aviso: HWND) -> io::Result<()> {
    let mut mensaje = MSG::default();
    loop {
        // GetMessageW espera mensajes del hilo sin ocupar la CPU en una espera activa.
        // Cero indica un cierre normal; -1 indica un error de la API.
        match unsafe { GetMessageW(&mut mensaje, null_mut(), 0, 0) } {
            0 => return Ok(()),
            -1 => return Err(io::Error::last_os_error()),
            _ => {}
        }

        unsafe {
            // Dejar que Windows gestione Tab y Mayús+Tab da acceso a los controles por teclado.
            if (WM_KEYFIRST..=WM_KEYLAST).contains(&mensaje.message) {
                let raiz = GetAncestor(mensaje.hwnd, GA_ROOT);
                if (raiz == ventana || raiz == aviso) && IsDialogMessageW(raiz, &mensaje) != 0 {
                    // Si Windows ya procesó la tecla para navegar, no la enviamos otra vez.
                    continue;
                }
            }
            // Windows convierte las teclas en caracteres y entrega el mensaje a la ventana destino.
            TranslateMessage(&mensaje);
            DispatchMessageW(&mensaje);
        }
    }
}

pub fn mostrar_error(error: &io::Error) {
    // El cuadro de error no tiene ventana propietaria: funciona incluso si el error ocurrió
    // antes de que se pudiera abrir la ventana principal.
    let mensaje = format!("No se pudo ejecutar el temporizador.\n\n{error}");
    let mensaje = texto_win32(&mensaje);
    unsafe {
        MessageBoxW(
            null_mut(),
            mensaje.as_ptr(),
            w!("Temporizador"),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn reintenta_el_mismo_estado_hasta_confirmar_la_escritura() {
        let mut cuenta = ActualizacionCuenta::default();
        let pendiente = EstadoAviso::Pendiente {
            error_persistente: true,
        };

        assert!(cuenta.comenzar(EstadoAviso::Detenido));
        cuenta.terminar(EstadoAviso::Detenido, true);

        // Windows rechaza el mensaje de reintento una vez. El estado no cambiará en el
        // siguiente pulso, pero debemos volver a escribir la etiqueta.
        assert!(cuenta.comenzar(pendiente));
        cuenta.terminar(pendiente, false);
        assert!(cuenta.comenzar(pendiente));
        cuenta.terminar(pendiente, true);
        assert!(!cuenta.comenzar(pendiente));
    }

    #[test]
    fn espera_a_que_termine_la_escritura_antes_de_actualizar_otro_estado() {
        let mut cuenta = ActualizacionCuenta::default();
        let en_cuenta = EstadoAviso::EnCuenta {
            segundos_restantes: 7,
        };

        // Una llamada a Win32 puede despachar otro evento antes de devolver el resultado.
        assert!(cuenta.comenzar(EstadoAviso::Detenido));
        assert!(!cuenta.comenzar(en_cuenta));
        cuenta.terminar(EstadoAviso::Detenido, true);

        assert!(cuenta.comenzar(en_cuenta));
        cuenta.terminar(en_cuenta, true);
        assert!(!cuenta.comenzar(en_cuenta));
    }
}
