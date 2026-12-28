// Controlador MVC: recibe acciones de la vista, consulta o modifica el modelo y devuelve
// lo que la vista debe mostrar. No depende de Win32, así que podemos probarlo sin ventanas.

// La vista obtiene el estado del aviso, los errores y los límites a través del controlador.
pub use crate::temporizador::{ErrorDeEntrada, EstadoAviso, INTERVALO_VALIDO};
use crate::temporizador::{Temporizador, Vencimiento};
use std::time::Duration;

// El formulario presta sus cadenas (`&str`) solo durante la acción; no hay que copiarlas
// para hacer la consulta. Si se aceptan, el modelo guarda su propia copia del mensaje.
pub enum Accion<'a> {
    Iniciar { minutos: &'a str, mensaje: &'a str },
    AplicarCambios { minutos: &'a str, mensaje: &'a str },
    Cancelar,
    // La vista pide comprobar si venció el intervalo; un pulso no obliga a avisar.
    Pulso,
    CerrarAviso,
}

// Son respuestas para la vista, no instrucciones de Win32. Las derivaciones permiten
// compararlas en las pruebas y mostrar sus valores si una prueba falla.
#[derive(Debug, PartialEq, Eq)]
pub enum Actualizacion {
    // El indicador permite distinguir el inicio de una edición para elegir dónde dejar el foco.
    EnMarcha { minutos: u64, iniciado: bool },
    EntradaInvalida(ErrorDeEntrada),
    Cancelado,
    MostrarAviso(String),
    OcultarAviso,
}

// El estado inicial es el del modelo por defecto: ningún temporizador en marcha.
#[derive(Default)]
pub struct Controlador {
    temporizador: Temporizador,
    // Windows puede enviar otro mensaje durante el intento; mantenemos un solo aviso en curso.
    aviso_en_curso: Option<Vencimiento>,
}

impl Controlador {
    pub fn estado_aviso(&self, ahora: Duration) -> EstadoAviso {
        self.temporizador.estado_aviso(ahora)
    }

    // `ahora` viene del reloj de la vista o de una prueba. `None` significa que no hay
    // nada que actualizar, por ejemplo si llega un pulso antes del siguiente aviso.
    pub fn procesar(&mut self, accion: Accion<'_>, ahora: Duration) -> Option<Actualizacion> {
        // El controlador decide qué acciones corresponden al estado actual, incluso si llega
        // una orden que la vista normalmente bloquearía con un botón desactivado.
        match accion {
            Accion::Iniciar { minutos, mensaje } if !self.temporizador.en_marcha() => {
                Some(self.guardar(minutos, mensaje, ahora, true))
            }
            Accion::AplicarCambios { minutos, mensaje } if self.temporizador.en_marcha() => {
                Some(self.guardar(minutos, mensaje, ahora, false))
            }
            Accion::Cancelar => {
                // Primero detenemos la sesión; luego la vista puede cerrar el aviso y
                // volver a habilitar el botón Iniciar.
                self.temporizador.cancelar();
                Some(Actualizacion::Cancelado)
            }
            Accion::Pulso if self.aviso_en_curso.is_none() => {
                let (vencimiento, mensaje) = self.temporizador.aviso_pendiente(ahora)?;
                self.aviso_en_curso = Some(vencimiento);
                // La respuesta posee el texto para usarlo cuando ya no se presta el modelo.
                Some(Actualizacion::MostrarAviso(mensaje.to_owned()))
            }
            // Cerrar la ventana del aviso solo cambia lo que se ve, no la programación.
            Accion::CerrarAviso => Some(Actualizacion::OcultarAviso),
            _ => None,
        }
    }

    pub fn terminar_aviso(&mut self, mostrado: bool, ahora: Duration) {
        // Liberamos el intento en ambos casos. Si la vista no pudo mostrarlo, el modelo
        // puede medir desde cuándo falla sin impedir que el siguiente pulso reintente.
        if let Some(vencimiento) = self.aviso_en_curso.take() {
            self.temporizador
                .registrar_resultado(vencimiento, mostrado, ahora);
        }
    }

    fn guardar(
        &mut self,
        minutos: &str,
        mensaje: &str,
        ahora: Duration,
        iniciado: bool,
    ) -> Actualizacion {
        // Ambas acciones delegan la validación y la programación al mismo método del modelo.
        // El controlador adapta el resultado para la vista y le deja elegir el texto del error.
        match self.temporizador.aplicar(minutos, mensaje, ahora) {
            Ok(minutos) => Actualizacion::EnMarcha { minutos, iniciado },
            Err(error) => Actualizacion::EntradaInvalida(error),
        }
    }
}

// Estas pruebas verifican las respuestas a las acciones; no necesitan botones ni ventanas.
#[cfg(test)]
mod pruebas {
    use super::*;

    // Construimos lecturas simuladas del reloj, en vez de esperar minutos de verdad.
    fn minuto(numero: u64) -> Duration {
        Duration::from_secs(numero * 60)
    }

    #[test]
    fn iniciar_devuelve_el_intervalo_y_los_pulsos_generan_avisos_recurrentes() {
        // Iniciar en el minuto 2 con intervalo de 5 sitúa los avisos en 7 y 12;
        // consultar dos veces en el mismo minuto no debe duplicar el aviso.
        let mut controlador = Controlador::default();
        let iniciar = Accion::Iniciar {
            minutos: "5",
            mensaje: "Descanso",
        };
        assert_eq!(
            controlador.procesar(iniciar, minuto(2)),
            Some(Actualizacion::EnMarcha {
                minutos: 5,
                iniciado: true,
            })
        );
        assert_eq!(controlador.procesar(Accion::Pulso, minuto(6)), None);

        for vencimiento in [7, 12] {
            assert_eq!(
                controlador.procesar(Accion::Pulso, minuto(vencimiento)),
                Some(Actualizacion::MostrarAviso("Descanso".into()))
            );
            controlador.terminar_aviso(true, minuto(vencimiento));
            assert_eq!(
                controlador.procesar(Accion::Pulso, minuto(vencimiento)),
                None
            );
        }
    }

    #[test]
    fn las_acciones_fuera_del_estado_correcto_no_alteran_la_sesion() {
        // Simulamos órdenes que los botones deshabilitados normalmente no enviarían
        // y comprobamos que no pueden reemplazar una sesión activa.
        let mut controlador = Controlador::default();
        let editar_sin_sesion = Accion::AplicarCambios {
            minutos: "1",
            mensaje: "Ignorado",
        };
        assert_eq!(controlador.procesar(editar_sin_sesion, minuto(0)), None);

        let iniciar = Accion::Iniciar {
            minutos: "5",
            mensaje: "Descanso",
        };
        controlador.procesar(iniciar, minuto(0));
        let iniciar_de_nuevo = Accion::Iniciar {
            minutos: "1",
            mensaje: "Ignorado",
        };
        assert_eq!(controlador.procesar(iniciar_de_nuevo, minuto(1)), None);
        assert_eq!(
            controlador.procesar(Accion::Pulso, minuto(5)),
            Some(Actualizacion::MostrarAviso("Descanso".into()))
        );
    }

    #[test]
    fn los_errores_indican_que_campo_corregir_sin_cambiar_el_aviso() {
        // Comprobamos los dos tipos de error que recibe la vista. El último pulso demuestra
        // que una edición inválida no cambió ni el intervalo ni el mensaje guardados.
        let mut controlador = Controlador::default();
        let inicio_invalido = Accion::Iniciar {
            minutos: "5,10",
            mensaje: "Descanso",
        };
        assert_eq!(
            controlador.procesar(inicio_invalido, minuto(0)),
            Some(Actualizacion::EntradaInvalida(ErrorDeEntrada::Intervalo))
        );
        controlador.procesar(
            Accion::Iniciar {
                minutos: "5",
                mensaje: "Descanso",
            },
            minuto(0),
        );
        let edicion_invalida = Accion::AplicarCambios {
            minutos: "11",
            mensaje: "  ",
        };
        assert_eq!(
            controlador.procesar(edicion_invalida, minuto(3)),
            Some(Actualizacion::EntradaInvalida(ErrorDeEntrada::Mensaje))
        );
        assert_eq!(
            controlador.procesar(Accion::Pulso, minuto(5)),
            Some(Actualizacion::MostrarAviso("Descanso".into()))
        );
    }

    #[test]
    fn aplicar_cambios_actualiza_el_aviso_y_no_reinicia_si_el_intervalo_es_igual() {
        // Cambiamos el texto justo antes del vencimiento. Esperamos el nuevo mensaje
        // en el minuto 5 original, no cinco minutos después de editar.
        let mut controlador = Controlador::default();
        controlador.procesar(
            Accion::Iniciar {
                minutos: "5",
                mensaje: "Descanso",
            },
            minuto(0),
        );
        let editar = Accion::AplicarCambios {
            minutos: "5",
            mensaje: "Nuevo mensaje",
        };
        assert_eq!(
            controlador.procesar(editar, minuto(4)),
            Some(Actualizacion::EnMarcha {
                minutos: 5,
                iniciado: false,
            })
        );
        assert_eq!(
            controlador.procesar(Accion::Pulso, minuto(5)),
            Some(Actualizacion::MostrarAviso("Nuevo mensaje".into()))
        );
    }

    #[test]
    fn cerrar_el_aviso_lo_oculta_y_cancelar_detiene_la_repeticion() {
        // Cerrar el primer aviso permite recibir el siguiente. Cancelar después sí impide
        // que se emita otro, aunque la vista siga enviando pulsos de reloj.
        let mut controlador = Controlador::default();
        controlador.procesar(
            Accion::Iniciar {
                minutos: "1",
                mensaje: "Descanso",
            },
            minuto(0),
        );
        controlador.procesar(Accion::Pulso, minuto(1));
        controlador.terminar_aviso(true, minuto(1));
        assert_eq!(
            controlador.procesar(Accion::CerrarAviso, minuto(1)),
            Some(Actualizacion::OcultarAviso)
        );
        assert_eq!(
            controlador.procesar(Accion::Pulso, minuto(2)),
            Some(Actualizacion::MostrarAviso("Descanso".into()))
        );
        assert_eq!(
            controlador.procesar(Accion::Cancelar, minuto(2)),
            Some(Actualizacion::Cancelado)
        );
        assert_eq!(controlador.procesar(Accion::Pulso, minuto(3)), None);
    }

    #[test]
    fn un_aviso_fallido_se_reintenta_hasta_que_la_vista_lo_muestra() {
        let mut controlador = Controlador::default();
        controlador.procesar(
            Accion::Iniciar {
                minutos: "1",
                mensaje: "Pausa",
            },
            minuto(0),
        );

        assert_eq!(
            controlador.procesar(Accion::Pulso, minuto(1)),
            Some(Actualizacion::MostrarAviso("Pausa".into()))
        );
        controlador.terminar_aviso(false, minuto(1));

        // El siguiente pulso todavía pertenece al mismo intervalo. El fallo no lo consume.
        assert_eq!(
            controlador.procesar(Accion::Pulso, minuto(1)),
            Some(Actualizacion::MostrarAviso("Pausa".into()))
        );
        controlador.terminar_aviso(true, minuto(1));
        assert_eq!(controlador.procesar(Accion::Pulso, minuto(1)), None);
        assert_eq!(
            controlador.procesar(Accion::Pulso, minuto(2)),
            Some(Actualizacion::MostrarAviso("Pausa".into()))
        );
    }

    #[test]
    fn confirmar_un_aviso_anterior_no_consume_el_de_una_programacion_nueva() {
        let mut controlador = Controlador::default();
        controlador.procesar(
            Accion::Iniciar {
                minutos: "1",
                mensaje: "Antes",
            },
            minuto(0),
        );
        assert_eq!(
            controlador.procesar(Accion::Pulso, minuto(1)),
            Some(Actualizacion::MostrarAviso("Antes".into()))
        );

        // Simulamos un cambio de intervalo mientras Windows todavía procesa el aviso anterior.
        controlador.procesar(
            Accion::AplicarCambios {
                minutos: "2",
                mensaje: "Después",
            },
            minuto(1),
        );
        assert_eq!(controlador.procesar(Accion::Pulso, minuto(3)), None);
        controlador.terminar_aviso(true, minuto(3));

        assert_eq!(
            controlador.procesar(Accion::Pulso, minuto(3)),
            Some(Actualizacion::MostrarAviso("Después".into()))
        );
    }

    #[test]
    fn la_cuenta_redondea_hacia_arriba_y_conserva_el_horario_tras_un_aviso_tardio() {
        let mut controlador = Controlador::default();
        let inicio = Duration::from_secs(8);
        controlador.procesar(
            Accion::Iniciar {
                minutos: "1",
                mensaje: "Pausa",
            },
            inicio,
        );

        assert_eq!(
            controlador.estado_aviso(inicio + Duration::from_millis(59_999)),
            EstadoAviso::EnCuenta {
                segundos_restantes: 1
            }
        );
        assert_eq!(
            controlador.estado_aviso(inicio + minuto(1)),
            EstadoAviso::Pendiente {
                error_persistente: false
            }
        );

        // Si el aviso se muestra 5 segundos tarde, el próximo sigue anclado al inicio.
        let tarde = inicio + Duration::from_secs(65);
        controlador.procesar(Accion::Pulso, tarde);
        controlador.terminar_aviso(true, tarde);
        assert_eq!(
            controlador.estado_aviso(tarde),
            EstadoAviso::EnCuenta {
                segundos_restantes: 55
            }
        );
    }

    #[test]
    fn la_cuenta_se_conserva_al_editar_el_mensaje_y_se_reinicia_al_cambiar_el_intervalo() {
        let mut controlador = Controlador::default();
        controlador.procesar(
            Accion::Iniciar {
                minutos: "1",
                mensaje: "Antes",
            },
            Duration::ZERO,
        );
        let ahora = Duration::from_secs(35);
        controlador.procesar(
            Accion::AplicarCambios {
                minutos: "1",
                mensaje: "Después",
            },
            ahora,
        );
        assert_eq!(
            controlador.estado_aviso(ahora),
            EstadoAviso::EnCuenta {
                segundos_restantes: 25
            }
        );

        controlador.procesar(
            Accion::AplicarCambios {
                minutos: "11",
                mensaje: "Después",
            },
            ahora,
        );
        assert_eq!(
            controlador.estado_aviso(ahora),
            EstadoAviso::EnCuenta {
                segundos_restantes: 660
            }
        );
        controlador.procesar(Accion::Cancelar, ahora);
        assert_eq!(controlador.estado_aviso(ahora), EstadoAviso::Detenido);
    }

    #[test]
    fn un_fallo_persistente_se_indica_hasta_que_el_aviso_consigue_mostrarse() {
        let mut controlador = Controlador::default();
        controlador.procesar(
            Accion::Iniciar {
                minutos: "1",
                mensaje: "Pausa",
            },
            Duration::ZERO,
        );

        let vencimiento = minuto(1);
        controlador.procesar(Accion::Pulso, vencimiento);
        controlador.terminar_aviso(false, vencimiento);
        let segundo_fallo = vencimiento + Duration::from_secs(1);
        controlador.procesar(Accion::Pulso, segundo_fallo);
        controlador.terminar_aviso(false, segundo_fallo);
        assert_eq!(
            controlador.estado_aviso(segundo_fallo),
            EstadoAviso::Pendiente {
                error_persistente: false
            }
        );

        // El segundo intento no reinicia el tiempo desde el primer fallo.
        let persistente = vencimiento + Duration::from_secs(2);
        assert_eq!(
            controlador.estado_aviso(persistente),
            EstadoAviso::Pendiente {
                error_persistente: true
            }
        );
        controlador.procesar(Accion::Pulso, persistente);
        controlador.terminar_aviso(true, persistente);
        assert_eq!(
            controlador.estado_aviso(persistente),
            EstadoAviso::EnCuenta {
                segundos_restantes: 58
            }
        );
        assert_eq!(
            controlador.estado_aviso(minuto(2)),
            EstadoAviso::Pendiente {
                error_persistente: false
            }
        );
    }
}
