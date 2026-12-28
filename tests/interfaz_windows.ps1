$ErrorActionPreference = 'Stop'

# La prueba usa el ejecutable real. Se ejecuta aparte de cargo test porque
# necesita una sesion de escritorio de Windows y espera un minuto real.
$ejecutable = Join-Path $PSScriptRoot '..\target\release\temporizador.exe'
if (-not (Test-Path -LiteralPath $ejecutable -PathType Leaf)) {
    throw 'Compila primero el ejecutable con cargo build --release --locked.'
}

Add-Type -AssemblyName System.Windows.Forms
if (-not ('PruebaInterfazTemporizador' -as [type])) {
    Add-Type -ReferencedAssemblies System.Windows.Forms -TypeDefinition @'
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Forms;

public static class PruebaInterfazTemporizador
{
    const uint WM_SETTEXT = 0x000C, WM_GETTEXT = 0x000D, WM_CLOSE = 0x0010, WM_COMMAND = 0x0111;
    const uint SMTO_ABORTIFHUNG = 2, GW_HWNDNEXT = 2;
    const int GWL_EXSTYLE = -20, WS_EX_TOPMOST = 8, SW_MINIMIZE = 6;

    delegate bool VisitarVentana(IntPtr ventana, IntPtr datos);

    [DllImport("user32.dll")] static extern bool EnumWindows(VisitarVentana visitar, IntPtr datos);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr ventana, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr ventana, StringBuilder clase, int capacidad);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr ventana, IntPtr anterior, string clase, string texto);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr ventana, uint mensaje, IntPtr argumento, IntPtr datos, uint opciones, uint espera, out IntPtr resultado);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr ventana, uint mensaje, IntPtr argumento, string datos, uint opciones, uint espera, out IntPtr resultado);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr ventana, uint mensaje, IntPtr argumento, StringBuilder datos, uint opciones, uint espera, out IntPtr resultado);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool PostMessage(IntPtr ventana, uint mensaje, IntPtr argumento, IntPtr datos);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowLong(IntPtr ventana, int indice);
    [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr ventana, uint relacion);
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr ventana);
    [DllImport("user32.dll")] static extern bool IsWindowEnabled(IntPtr ventana);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr ventana);
    [DllImport("user32.dll")] static extern bool ShowWindowAsync(IntPtr ventana, int accion);

    static IntPtr VentanaDelProceso(int pid, string clase)
    {
        // El PID evita interactuar por accidente con otro temporizador abierto por el usuario.
        var encontrada = IntPtr.Zero;
        EnumWindows((ventana, datos) => {
            uint id;
            GetWindowThreadProcessId(ventana, out id);
            if (id != pid) return true;

            var nombre = new StringBuilder(128);
            GetClassName(ventana, nombre, nombre.Capacity);
            if (nombre.ToString() != clase) return true;

            encontrada = ventana;
            return false;
        }, IntPtr.Zero);
        return encontrada;
    }

    static void Comprobar(bool resultado, string error)
    {
        if (!resultado) throw new InvalidOperationException(error);
    }

    static void Esperar(Func<bool> condicion, int segundos, string error)
    {
        var espera = Stopwatch.StartNew();
        do {
            // Mantenemos receptiva la ventana que sirve de referencia para comparar posiciones.
            Application.DoEvents();
            if (condicion()) return;
            Thread.Sleep(100);
        } while (espera.Elapsed.TotalSeconds < segundos);
        throw new TimeoutException(error);
    }

    static string Leer(IntPtr control)
    {
        var texto = new StringBuilder(512);
        IntPtr caracteres;
        Comprobar(SendMessageTimeout(control, WM_GETTEXT, (IntPtr)texto.Capacity, texto,
            SMTO_ABORTIFHUNG, 3000, out caracteres) != IntPtr.Zero, "El control no devolvio su texto.");
        return texto.ToString();
    }

    static void Escribir(IntPtr control, string texto)
    {
        IntPtr resultado;
        Comprobar(SendMessageTimeout(control, WM_SETTEXT, IntPtr.Zero, texto,
            SMTO_ABORTIFHUNG, 3000, out resultado) != IntPtr.Zero && resultado != IntPtr.Zero,
            "El control no acepto el texto.");
    }

    static void Pulsar(IntPtr ventana, int id, IntPtr boton)
    {
        // WM_COMMAND entra por el mismo manejador que un clic, sin mover el puntero del usuario.
        IntPtr resultado;
        Comprobar(SendMessageTimeout(ventana, WM_COMMAND, (IntPtr)id, boton,
            SMTO_ABORTIFHUNG, 3000, out resultado) != IntPtr.Zero, "El boton no respondio.");
    }

    static bool Encima(IntPtr ventana, IntPtr otra)
    {
        for (var siguiente = GetWindow(ventana, GW_HWNDNEXT); siguiente != IntPtr.Zero;
            siguiente = GetWindow(siguiente, GW_HWNDNEXT)) {
            if (siguiente == otra) return true;
        }
        return false;
    }

    static int SegundosRestantes(IntPtr cuenta)
    {
        // Leemos lo que ve el usuario. -1 distingue una etiqueta detenida o pendiente.
        const string prefijo = "Pr\u00f3ximo aviso en ";
        var texto = Leer(cuenta);
        if (!texto.StartsWith(prefijo, StringComparison.Ordinal)) return -1;

        var partes = texto.Substring(prefijo.Length).Split(':');
        int minutos, segundos;
        if (partes.Length != 2 || !int.TryParse(partes[0], out minutos) ||
            !int.TryParse(partes[1], out segundos) || segundos < 0 || segundos >= 60) {
            throw new InvalidOperationException("La cuenta no tiene formato minutos:segundos.");
        }
        return minutos * 60 + segundos;
    }

    public static void Ejecutar(string ruta)
    {
        using (var app = Process.Start(ruta))
        using (var otra = new Form()) {
            var principal = IntPtr.Zero;
            try {
                Esperar(() => IsWindowVisible(principal = VentanaDelProceso(app.Id, "TemporizadorRustPrincipal")),
                    10, "No se abrio el temporizador.");
                var aviso = VentanaDelProceso(app.Id, "TemporizadorRustAviso");
                var pregunta = FindWindowEx(principal, IntPtr.Zero, "Static", null);
                var minutos = FindWindowEx(principal, IntPtr.Zero, "Edit", null);
                var mensaje = FindWindowEx(principal, minutos, "Edit", null);
                var textoAviso = FindWindowEx(aviso, IntPtr.Zero, "Edit", null);
                var iniciar = FindWindowEx(principal, IntPtr.Zero, "Button", "Iniciar");
                var aplicar = FindWindowEx(principal, IntPtr.Zero, "Button", "Aplicar cambios");
                var cancelar = FindWindowEx(principal, IntPtr.Zero, "Button", "Cancelar");
                var estado = FindWindowEx(principal, cancelar, "Static", null);
                var cuenta = FindWindowEx(principal, estado, "Static", null);
                Comprobar(aviso != IntPtr.Zero && textoAviso != IntPtr.Zero && estado != IntPtr.Zero && cuenta != IntPtr.Zero,
                    "Faltan controles.");
                Comprobar(Leer(pregunta).Contains("(1 a 100000)"), "La pregunta no muestra los limites esperados.");
                Comprobar(Leer(cuenta) == "Pr\u00f3ximo aviso: \u2014", "La cuenta no empieza detenida.");

                // La entrada invalida no inicia una sesion. Luego probamos la edicion en marcha.
                Escribir(minutos, "0");
                Escribir(mensaje, "Pausa");
                Pulsar(principal, 101, iniciar);
                Comprobar(Leer(estado).Contains("entre 1 y 100000") && !IsWindowEnabled(cancelar),
                    "No se rechazo el intervalo invalido.");
                Escribir(minutos, "11");
                Pulsar(principal, 101, iniciar);
                Comprobar(IsWindowEnabled(aplicar) && IsWindowEnabled(cancelar), "No se inicio la sesion.");

                var segundosAlInicio = SegundosRestantes(cuenta);
                Comprobar(segundosAlInicio >= 655 && segundosAlInicio <= 660, "La cuenta no parte de 11 minutos.");
                Esperar(() => {
                    var restante = SegundosRestantes(cuenta);
                    return restante > 0 && restante < segundosAlInicio;
                }, 5, "La cuenta no avanzo.");
                const string texto = "Atenci\u00f3n: mensaje editado";
                var segundosAntesDeEditar = SegundosRestantes(cuenta);
                Escribir(mensaje, texto);
                Pulsar(principal, 102, aplicar);
                var segundosTrasEditar = SegundosRestantes(cuenta);
                Comprobar(segundosTrasEditar > 0 && segundosTrasEditar <= segundosAntesDeEditar,
                    "Editar solo el mensaje reinicio la cuenta.");

                Escribir(minutos, "1");
                var reloj = Stopwatch.StartNew();
                Pulsar(principal, 102, aplicar);
                Comprobar(Leer(estado).Contains("cada 1 minuto."), "El nuevo intervalo no se aplico.");
                var segundosTrasCambiar = SegundosRestantes(cuenta);
                Comprobar(segundosTrasCambiar >= 55 && segundosTrasCambiar <= 60,
                    "Cambiar el intervalo no reinicio la cuenta.");
                // Preparamos la ventana de referencia antes de minimizar. Asi no
                // introducimos otra operacion de ventanas durante la observacion.
                otra.Text = "Ventana temporal para comprobar el aviso";
                otra.Show();
                Comprobar(IsWindowVisible(otra.Handle), "La ventana de referencia no esta visible.");

                Comprobar(ShowWindowAsync(principal, SW_MINIMIZE), "Windows rechazo la orden de minimizar.");
                Esperar(() => IsIconic(principal), 8, "La ventana principal no se minimizo.");
                Esperar(() => {
                    var visible = IsWindowVisible(aviso);
                    Comprobar(IsIconic(principal), string.Format(
                        "La ventana principal se restauro a los {0:F2} s. Aviso visible: {1}.",
                        reloj.Elapsed.TotalSeconds, visible));
                    return visible;
                }, 75, "El aviso no se mostro durante la espera de 75 s.");
                var tiempo = reloj.Elapsed.TotalSeconds;
                Comprobar(tiempo >= 59, string.Format("El aviso se adelanto: aparecio a los {0:F2} s.", tiempo));
                Comprobar(Leer(textoAviso) == texto, "El aviso no muestra el mensaje editado.");
                Comprobar((GetWindowLong(aviso, GWL_EXSTYLE) & WS_EX_TOPMOST) != 0 && Encima(aviso, otra.Handle),
                    "El aviso no quedo encima de la otra ventana.");
                Esperar(() => SegundosRestantes(cuenta) >= 50, 5, "No se mostro la cuenta del siguiente aviso.");

                Pulsar(principal, 103, cancelar);
                Comprobar(!IsWindowVisible(aviso) && IsWindowEnabled(iniciar) && !IsWindowEnabled(cancelar),
                    "Cancelar no oculto el aviso o no restablecio los botones.");
                Comprobar(Leer(cuenta) == "Pr\u00f3ximo aviso: \u2014", "Cancelar no detuvo la cuenta.");
                PostMessage(principal, WM_CLOSE, IntPtr.Zero, IntPtr.Zero);
                Comprobar(app.WaitForExit(5000) && app.ExitCode == 0, "La aplicacion no salio limpiamente.");
                Console.WriteLine("Interfaz verificada: validacion, cuenta regresiva, edicion, aviso a los {0:F2} s con el temporizador minimizado, cancelacion y cierre.", tiempo);
            } finally {
                // Si falla una asercion, clausuramos exclusivamente el proceso creado por la prueba.
                if (!app.HasExited) {
                    if (principal != IntPtr.Zero) PostMessage(principal, WM_CLOSE, IntPtr.Zero, IntPtr.Zero);
                    if (!app.WaitForExit(2000)) app.Kill();
                }
            }
        }
    }
}
'@
}

[PruebaInterfazTemporizador]::Ejecutar((Resolve-Path -LiteralPath $ejecutable).Path)
