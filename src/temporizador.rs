// Modelo MVC: valida los datos y calcula cuándo corresponde avisar.
// Recibe lecturas de tiempo desde fuera para que la misma lógica sirva en Windows y en pruebas.

use std::{ops::RangeInclusive, time::Duration};

// La validación y los textos de la vista consultan los mismos límites.
pub const INTERVALO_VALIDO: RangeInclusive<u64> = 1..=100_000;
// Los fallos breves se reintentan sin mostrar al usuario un error que podría desaparecer enseguida.
const DEMORA_PARA_INFORMAR_FALLO: Duration = Duration::from_secs(2);

// Solo se crean ajustes válidos. Guardamos el intervalo como Duration para trabajar con
// la misma unidad que usa el reloj, y el mensaje como String para conservarlo entre avisos.
#[derive(Debug, PartialEq, Eq)]
struct Ajustes {
    intervalo: Duration,
    mensaje: String,
}

// Identificamos el campo que debe corregirse. La vista decide cómo explicárselo al usuario.
#[derive(Debug, PartialEq, Eq)]
pub enum ErrorDeEntrada {
    Intervalo,
    Mensaje,
}

// Estado que la vista puede consultar sin emitir ni confirmar un aviso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstadoAviso {
    Detenido,
    EnCuenta { segundos_restantes: u64 },
    Pendiente { error_persistente: bool },
}

impl Ajustes {
    fn validar(minutos: &str, mensaje: &str) -> Result<Self, ErrorDeEntrada> {
        // Permitimos espacios alrededor de la entrada, pero exigimos dígitos en su interior.
        // Así rechazamos signos, decimales y listas antes de intentar convertirla.
        let minutos = minutos.trim();
        if !minutos.bytes().all(|caracter| caracter.is_ascii_digit()) {
            return Err(ErrorDeEntrada::Intervalo);
        }
        // La conversión rechaza una cadena vacía o un entero demasiado grande para u64.
        // La comprobación de rango descarta también el cero, que no puede ser un intervalo.
        let minutos = minutos
            .parse::<u64>()
            .ok()
            .filter(|minutos| INTERVALO_VALIDO.contains(minutos))
            .ok_or(ErrorDeEntrada::Intervalo)?;

        // Comprobamos los espacios sin quitarlos del mensaje que se va a mostrar.
        if mensaje.trim().is_empty() {
            return Err(ErrorDeEntrada::Mensaje);
        }

        // A partir de aquí el modelo usa una duración; la conversión a segundos se hace una vez.
        Ok(Self {
            intervalo: Duration::from_secs(minutos * 60),
            mensaje: mensaje.to_owned(),
        })
    }
}

// Una sola opción representa los dos estados: `None` es detenido y `Some` contiene la sesión.
// `Default` empieza en `None`, sin necesidad de mantener aparte un indicador de actividad.
#[derive(Default)]
pub struct Temporizador {
    sesion: Option<Sesion>,
    programacion: u64,
}

struct Sesion {
    ajustes: Ajustes,
    // Lectura del reloj al iniciar o cambiar el intervalo.
    inicio: Duration,
    // Número de intervalo ya atendido; cero significa que aún no se avisó.
    ultimo_periodo: u64,
    // Guardamos el primer fallo sin sobrescribirlo en cada reintento.
    primer_fallo: Option<Duration>,
}

enum Progreso {
    EnCuenta(u64),
    Vencido(u64),
}

impl Sesion {
    fn progreso(&self, ahora: Duration) -> Progreso {
        // Tanto el aviso como la cuenta se calculan desde el mismo inicio de sesión.
        // La resta saturada devuelve cero si la lectura recibida es anterior al inicio.
        let transcurridos = ahora.saturating_sub(self.inicio).as_secs();
        let intervalo = self.ajustes.intervalo.as_secs();
        let periodo = transcurridos / intervalo;

        if periodo > self.ultimo_periodo {
            Progreso::Vencido(periodo)
        } else {
            // Al restar segundos completos mostramos el tiempo restante redondeado hacia
            // arriba: con 59,9 segundos transcurridos aún mostramos 00:01 en un minuto.
            Progreso::EnCuenta(intervalo - transcurridos % intervalo)
        }
    }
}

// Identifica el periodo y la programación a la que pertenece. Así, una confirmación
// tardía de la vista no marca un aviso de un intervalo que acaba de cambiar.
#[derive(Debug, PartialEq, Eq)]
pub struct Vencimiento {
    programacion: u64,
    periodo: u64,
}

impl Temporizador {
    pub fn aplicar(
        &mut self,
        minutos: &str,
        mensaje: &str,
        ahora: Duration,
    ) -> Result<u64, ErrorDeEntrada> {
        // Validamos todo antes de tocar la sesión: `?` devuelve el error y deja intacta
        // la programación si la entrada no es válida.
        let ajustes = Ajustes::validar(minutos, mensaje)?;
        // Devolvemos el intervalo en minutos para que la vista pueda mostrar el valor aceptado.
        let minutos = ajustes.intervalo.as_secs() / 60;

        match self.sesion.as_mut() {
            // Comparamos el valor ya validado, no cómo se escribió: «005» y «5» son iguales.
            // Con el mismo intervalo solo cambia el mensaje y se conserva la programación.
            Some(sesion) if sesion.ajustes.intervalo == ajustes.intervalo => {
                sesion.ajustes.mensaje = ajustes.mensaje;
            }
            _ => {
                // Sin sesión previa o con otro intervalo, el siguiente aviso debe esperar
                // un intervalo completo contado desde esta confirmación.
                self.programacion = self.programacion.wrapping_add(1);
                self.sesion = Some(Sesion {
                    ajustes,
                    inicio: ahora,
                    ultimo_periodo: 0,
                    primer_fallo: None,
                });
            }
        }

        Ok(minutos)
    }

    pub fn en_marcha(&self) -> bool {
        // Consultar la misma opción evita que el estado de actividad se desincronice.
        self.sesion.is_some()
    }

    pub fn aviso_pendiente(&self, ahora: Duration) -> Option<(Vencimiento, &str)> {
        // Si no hay sesión, `?` devuelve `None` sin hacer ningún cálculo.
        let sesion = self.sesion.as_ref()?;
        let Progreso::Vencido(periodo) = sesion.progreso(ahora) else {
            return None;
        };

        // Consultar no consume el aviso. Devolvemos el periodo actual para que un retraso
        // de varios intervalos produzca un único aviso, sin recuperar los anteriores.
        let vencimiento = Vencimiento {
            programacion: self.programacion,
            periodo,
        };
        Some((vencimiento, &sesion.ajustes.mensaje))
    }

    pub fn estado_aviso(&self, ahora: Duration) -> EstadoAviso {
        let Some(sesion) = self.sesion.as_ref() else {
            return EstadoAviso::Detenido;
        };
        match sesion.progreso(ahora) {
            Progreso::EnCuenta(segundos_restantes) => EstadoAviso::EnCuenta { segundos_restantes },
            Progreso::Vencido(_) => EstadoAviso::Pendiente {
                error_persistente: sesion.primer_fallo.is_some_and(|primero| {
                    ahora.saturating_sub(primero) >= DEMORA_PARA_INFORMAR_FALLO
                }),
            },
        }
    }

    pub fn registrar_resultado(
        &mut self,
        vencimiento: Vencimiento,
        mostrado: bool,
        ahora: Duration,
    ) {
        // Un resultado tardío o duplicado puede pertenecer a un aviso que ya no está pendiente.
        if vencimiento.programacion == self.programacion
            && let Some(sesion) = self.sesion.as_mut()
            && vencimiento.periodo > sesion.ultimo_periodo
        {
            if mostrado {
                // Confirmar el aviso limpia el error y vuelve a mostrar la cuenta del siguiente.
                sesion.ultimo_periodo = vencimiento.periodo;
                sesion.primer_fallo = None;
            } else {
                // El periodo sigue sin confirmar, de modo que el siguiente pulso reintenta.
                sesion.primer_fallo.get_or_insert(ahora);
            }
        }
    }

    pub fn cancelar(&mut self) {
        // Descartar la sesión hace que los pulsos futuros se ignoren. Cancelarla de nuevo
        // deja el mismo estado y un inicio posterior crea su propia programación.
        self.sesion = None;
    }
}

// Cargo incluye este módulo al ejecutar las pruebas, pero no en el ejecutable normal.
#[cfg(test)]
mod pruebas {
    use super::*;

    // Construye lecturas de tiempo simuladas para probar en milisegundos avisos separados por minutos.
    fn minuto(numero: u64) -> Duration {
        Duration::from_secs(numero * 60)
    }

    // Simula que la vista mostró el mensaje que esperaba la prueba.
    fn confirmar_aviso_esperado(temporizador: &mut Temporizador, ahora: Duration, esperado: &str) {
        let (vencimiento, mensaje) = temporizador
            .aviso_pendiente(ahora)
            .expect("debería haber un aviso pendiente");
        assert_eq!(mensaje, esperado);
        temporizador.registrar_resultado(vencimiento, true, ahora);
    }

    #[test]
    fn acepta_un_intervalo_entero_con_espacios_y_mensaje_unicode() {
        // Los espacios del intervalo no impiden convertirlo; los caracteres del mensaje
        // deben conservarse tal como los escribió el usuario.
        let ajustes = Ajustes::validar(" \t11 ", "¡Atención! Revisión en 5 minutos.").unwrap();

        assert_eq!(ajustes.intervalo, Duration::from_secs(11 * 60));
        assert_eq!(ajustes.mensaje, "¡Atención! Revisión en 5 minutos.");
    }

    #[test]
    fn acepta_los_dos_extremos_del_intervalo() {
        // Verificamos que ambos límites sean inclusivos y se conviertan correctamente.
        for minutos in [1, 100_000] {
            let ajustes = Ajustes::validar(&minutos.to_string(), "Un aviso").unwrap();
            assert_eq!(ajustes.intervalo, Duration::from_secs(minutos * 60));
        }
    }

    #[test]
    fn rechaza_listas_decimales_y_valores_fuera_de_rango() {
        // Cubrimos formatos inválidos y números rechazados por el rango. El tercer argumento
        // de assert_eq! indica qué entrada provocó un fallo si se rompe la validación.
        for entrada in [
            "",
            " ",
            "1,3",
            "5.5",
            "-1",
            "+1",
            "0",
            "100001",
            "999999999999",
        ] {
            assert_eq!(
                Ajustes::validar(entrada, "Un aviso"),
                Err(ErrorDeEntrada::Intervalo),
                "Se esperaba rechazar {entrada:?}"
            );
        }
    }

    #[test]
    fn rechaza_un_mensaje_vacio_o_en_blanco() {
        // Un texto compuesto solo de espacios, tabulaciones o saltos tampoco puede ser un aviso.
        for entrada in ["", " \t\r\n"] {
            assert_eq!(Ajustes::validar("5", entrada), Err(ErrorDeEntrada::Mensaje));
        }
    }

    #[test]
    fn repite_el_aviso_cada_cinco_minutos_desde_el_inicio() {
        // Arrancamos en el minuto 2 para probar que los avisos se cuentan desde el inicio
        // de la sesión, no desde el minuto cero del reloj.
        let mut temporizador = Temporizador::default();
        assert_eq!(temporizador.aplicar("5", "Pausa", minuto(2)), Ok(5));
        assert!(temporizador.en_marcha());

        // Un pulso un milisegundo antes del vencimiento todavía no debe emitir el aviso.
        assert_eq!(
            temporizador.aviso_pendiente(minuto(7) - Duration::from_millis(1)),
            None
        );
        // Cada vencimiento produce exactamente un aviso, aunque se consulte dos veces.
        for vencimiento in [7, 12, 17] {
            confirmar_aviso_esperado(&mut temporizador, minuto(vencimiento), "Pausa");
            assert_eq!(temporizador.aviso_pendiente(minuto(vencimiento)), None);
        }
    }

    #[test]
    fn tras_un_retraso_avisa_una_vez_y_mantiene_la_frecuencia_original() {
        // Simulamos que no se consultó hasta el minuto 12: solo se emite un aviso y
        // el siguiente sigue siendo el del minuto 15, en vez de desplazarse al 17.
        let mut temporizador = Temporizador::default();
        temporizador.aplicar("5", "Pausa", Duration::ZERO).unwrap();

        confirmar_aviso_esperado(&mut temporizador, minuto(12), "Pausa");
        assert_eq!(temporizador.aviso_pendiente(minuto(12)), None);
        assert_eq!(temporizador.aviso_pendiente(minuto(14)), None);
        confirmar_aviso_esperado(&mut temporizador, minuto(15), "Pausa");
    }

    #[test]
    fn cambiar_el_intervalo_cuenta_desde_la_confirmacion() {
        // Cambiar de 5 a 11 en el minuto 6 cancela el vencimiento anterior. El nuevo
        // intervalo completo termina en el minuto 17 y se repite en el 28.
        let mut temporizador = Temporizador::default();
        temporizador.aplicar("5", "Pausa", Duration::ZERO).unwrap();
        confirmar_aviso_esperado(&mut temporizador, minuto(5), "Pausa");

        assert_eq!(temporizador.aplicar("11", "Descanso", minuto(6)), Ok(11));
        assert_eq!(temporizador.aviso_pendiente(minuto(10)), None);
        assert_eq!(temporizador.aviso_pendiente(minuto(16)), None);
        confirmar_aviso_esperado(&mut temporizador, minuto(17), "Descanso");
        confirmar_aviso_esperado(&mut temporizador, minuto(28), "Descanso");
    }

    #[test]
    fn cambiar_solo_el_mensaje_conserva_el_horario() {
        // Los ceros a la izquierda representan el mismo intervalo: cambia el mensaje,
        // pero el próximo aviso sigue previsto para el minuto 10.
        let mut temporizador = Temporizador::default();
        temporizador.aplicar("5", "Pausa", Duration::ZERO).unwrap();
        confirmar_aviso_esperado(&mut temporizador, minuto(5), "Pausa");

        temporizador
            .aplicar("005", "Nuevo mensaje", minuto(6))
            .unwrap();
        assert_eq!(temporizador.aviso_pendiente(minuto(6)), None);
        confirmar_aviso_esperado(&mut temporizador, minuto(10), "Nuevo mensaje");
    }

    #[test]
    fn una_edicion_invalida_conserva_el_intervalo_y_el_mensaje() {
        // Un error no puede iniciar una sesión. Si ya hay una, un error en cualquiera
        // de los dos campos deja en vigor tanto el intervalo como el mensaje anterior.
        let mut temporizador = Temporizador::default();
        assert_eq!(
            temporizador.aplicar("0", "Pausa", Duration::ZERO),
            Err(ErrorDeEntrada::Intervalo)
        );
        assert!(!temporizador.en_marcha());
        temporizador.aplicar("5", "Pausa", Duration::ZERO).unwrap();

        assert_eq!(
            temporizador.aplicar("11", " ", minuto(4)),
            Err(ErrorDeEntrada::Mensaje)
        );
        assert_eq!(
            temporizador.aplicar("1,2", "Otro mensaje", minuto(4)),
            Err(ErrorDeEntrada::Intervalo)
        );
        confirmar_aviso_esperado(&mut temporizador, minuto(5), "Pausa");
    }

    #[test]
    fn cancelar_borra_la_sesion_y_permite_empezar_de_nuevo() {
        // Dos cancelaciones seguidas no dejan avisos pendientes; al volver a iniciar,
        // el nuevo mensaje tiene un horario independiente del anterior.
        let mut temporizador = Temporizador::default();
        temporizador
            .aplicar("5", "Anterior", Duration::ZERO)
            .unwrap();
        temporizador.cancelar();
        temporizador.cancelar();
        assert!(!temporizador.en_marcha());
        assert_eq!(temporizador.aviso_pendiente(minuto(10)), None);

        temporizador
            .aplicar("1", "Nueva sesión", minuto(10))
            .unwrap();
        assert_eq!(temporizador.aviso_pendiente(minuto(10)), None);
        confirmar_aviso_esperado(&mut temporizador, minuto(11), "Nueva sesión");
    }
}
