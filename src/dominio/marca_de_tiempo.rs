//! Marca de tiempo en UTC, con precisión de segundos, y día de la semana.

use chrono::{
    DateTime, Datelike, Days, NaiveDate, NaiveDateTime, TimeDelta, Timelike, Utc, Weekday,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiaDeLaSemana {
    Lunes,
    Martes,
    Miercoles,
    Jueves,
    Viernes,
    Sabado,
    Domingo,
}

/// Combinación de día de la semana y hora del día (por ejemplo, lunes de 08:00 a 08:59).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FranjaHoraria {
    pub dia_de_la_semana: DiaDeLaSemana,
    pub hora_del_dia: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorDeMarcaDeTiempo {
    ComponentesInvalidos,
    TextoNoIso8601Utc(String),
}

/// Instante en UTC con precisión de segundos. Se escribe en ISO 8601: `AAAA-MM-DDTHH:MM:SSZ`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MarcaDeTiempoUtc(DateTime<Utc>);

const FORMATO_ISO_8601_UTC: &str = "%Y-%m-%dT%H:%M:%SZ";

impl MarcaDeTiempoUtc {
    pub fn desde_componentes(
        anio: i32,
        mes: u32,
        dia: u32,
        hora: u32,
        minuto: u32,
        segundo: u32,
    ) -> Result<Self, ErrorDeMarcaDeTiempo> {
        NaiveDate::from_ymd_opt(anio, mes, dia)
            .and_then(|fecha| fecha.and_hms_opt(hora, minuto, segundo))
            .map(|fecha_y_hora| MarcaDeTiempoUtc(fecha_y_hora.and_utc()))
            .ok_or(ErrorDeMarcaDeTiempo::ComponentesInvalidos)
    }

    /// Para los adaptadores que obtienen la hora de `chrono` (por ejemplo, el reloj del sistema).
    /// Descarta las fracciones de segundo.
    pub fn desde_fecha_y_hora_de_chrono(fecha_y_hora: DateTime<Utc>) -> Self {
        let fecha_y_hora_sin_fracciones_de_segundo = fecha_y_hora
            .with_nanosecond(0)
            // PANIC: 0 nanosegundos siempre es un valor válido para `with_nanosecond`.
            .expect("0 nanosegundos es un valor válido");
        MarcaDeTiempoUtc(fecha_y_hora_sin_fracciones_de_segundo)
    }

    pub fn desde_texto_iso_8601(texto: &str) -> Result<Self, ErrorDeMarcaDeTiempo> {
        NaiveDateTime::parse_from_str(texto, FORMATO_ISO_8601_UTC)
            .map(|fecha_y_hora| MarcaDeTiempoUtc(fecha_y_hora.and_utc()))
            .map_err(|_| ErrorDeMarcaDeTiempo::TextoNoIso8601Utc(texto.to_string()))
    }

    pub fn a_texto_iso_8601(&self) -> String {
        self.0.format(FORMATO_ISO_8601_UTC).to_string()
    }

    pub fn anio(&self) -> i32 {
        self.0.year()
    }

    pub fn mes(&self) -> u32 {
        self.0.month()
    }

    pub fn dia(&self) -> u32 {
        self.0.day()
    }

    pub fn hora_del_dia(&self) -> u32 {
        self.0.hour()
    }

    pub fn minuto(&self) -> u32 {
        self.0.minute()
    }

    pub fn segundo(&self) -> u32 {
        self.0.second()
    }

    pub fn dia_de_la_semana(&self) -> DiaDeLaSemana {
        match self.0.weekday() {
            Weekday::Mon => DiaDeLaSemana::Lunes,
            Weekday::Tue => DiaDeLaSemana::Martes,
            Weekday::Wed => DiaDeLaSemana::Miercoles,
            Weekday::Thu => DiaDeLaSemana::Jueves,
            Weekday::Fri => DiaDeLaSemana::Viernes,
            Weekday::Sat => DiaDeLaSemana::Sabado,
            Weekday::Sun => DiaDeLaSemana::Domingo,
        }
    }

    pub fn franja_horaria(&self) -> FranjaHoraria {
        FranjaHoraria {
            dia_de_la_semana: self.dia_de_la_semana(),
            hora_del_dia: self.hora_del_dia(),
        }
    }

    pub fn restar_dias(self, numero_de_dias: u16) -> Self {
        let fecha_y_hora_anterior = self
            .0
            .checked_sub_days(Days::new(u64::from(numero_de_dias)))
            // PANIC: como mucho se restan u16::MAX días (unos 179 años); partiendo de una fecha
            // real, el resultado queda muy lejos del límite de chrono (año -262143).
            .expect("restar como mucho 179 años no sale del rango de chrono");
        MarcaDeTiempoUtc(fecha_y_hora_anterior)
    }

    pub fn sumar_segundos(self, numero_de_segundos: u32) -> Self {
        let fecha_y_hora_posterior = self
            .0
            .checked_add_signed(TimeDelta::seconds(i64::from(numero_de_segundos)))
            // PANIC: como mucho se suman u32::MAX segundos (unos 136 años); partiendo de una
            // fecha real, el resultado queda muy lejos del límite de chrono (año 262143).
            .expect("sumar como mucho 136 años no sale del rango de chrono");
        MarcaDeTiempoUtc(fecha_y_hora_posterior)
    }
}
