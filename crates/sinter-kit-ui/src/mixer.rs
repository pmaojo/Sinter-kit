//! Canal de mezclador: modelo testeable del mixer strip compuesto.
//! Valores normalizados 0..=1; las conversiones a dB/pan viven aquí,
//! no en el dibujo ni en el gesto.

use crate::color::Color;

/// Qué subcontrol del strip se está tocando (gesto y dibujo comparten).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripControl {
    Gain,
    EqHigh,
    EqMid,
    EqLow,
    SendA,
    SendB,
    Pan,
    Mute,
    Solo,
    Fader,
}

/// Rol del strip en la mesa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StripKind {
    #[default]
    Channel,
    /// Retorno de efecto (recibe de los sends).
    Return,
    Master,
}

/// Estado completo de un canal.
#[derive(Debug, Clone, PartialEq)]
pub struct ChannelStrip {
    pub name: String,
    pub kind: StripKind,
    pub color: Color,
    /// Trim de entrada 0..=1 (0.5 = 0 dB, rango ±18 dB).
    pub gain: f32,
    /// EQ de 3 bandas, 0.5 = plano (±15 dB).
    pub eq_high: f32,
    pub eq_mid: f32,
    pub eq_low: f32,
    pub send_a: f32,
    pub send_b: f32,
    /// Sends pre-fader (si no, post-fader, lo habitual en reverb).
    pub send_pre_a: bool,
    pub send_pre_b: bool,
    /// 0 = izquierda, 0.5 = centro, 1 = derecha.
    pub pan: f32,
    pub mute: bool,
    pub solo: bool,
    /// Fader 0..=1 con taper de mesa: 0.75 ≈ 0 dB.
    pub fader: f32,
    /// Nivel para el medidor LED y su peak hold.
    pub level: f32,
    pub peak: f32,
}

impl Default for ChannelStrip {
    fn default() -> Self {
        Self {
            name: "CH".into(),
            kind: StripKind::Channel,
            color: Color::rgb(238, 106, 32),
            gain: 0.5,
            eq_high: 0.5,
            eq_mid: 0.5,
            eq_low: 0.5,
            send_a: 0.0,
            send_b: 0.0,
            send_pre_a: false,
            send_pre_b: false,
            pan: 0.5,
            mute: false,
            solo: false,
            fader: 0.75,
            level: 0.0,
            peak: 0.0,
        }
    }
}

impl ChannelStrip {
    /// Valor normalizado de un subcontrol continuo.
    #[must_use]
    pub fn get(&self, control: StripControl) -> f32 {
        match control {
            StripControl::Gain => self.gain,
            StripControl::EqHigh => self.eq_high,
            StripControl::EqMid => self.eq_mid,
            StripControl::EqLow => self.eq_low,
            StripControl::SendA => self.send_a,
            StripControl::SendB => self.send_b,
            StripControl::Pan => self.pan,
            StripControl::Fader => self.fader,
            StripControl::Mute => f32::from(self.mute),
            StripControl::Solo => f32::from(self.solo),
        }
    }
    /// Fija un subcontrol continuo (mute/solo se basculan, no se fijan).
    pub fn set(&mut self, control: StripControl, value: f32) {
        let v = value.clamp(0.0, 1.0);
        match control {
            StripControl::Gain => self.gain = v,
            StripControl::EqHigh => self.eq_high = v,
            StripControl::EqMid => self.eq_mid = v,
            StripControl::EqLow => self.eq_low = v,
            StripControl::SendA => self.send_a = v,
            StripControl::SendB => self.send_b = v,
            StripControl::Pan => self.pan = v,
            StripControl::Fader => self.fader = v,
            StripControl::Mute | StripControl::Solo => {}
        }
    }
    pub fn toggle(&mut self, control: StripControl) {
        match control {
            StripControl::Mute => self.mute = !self.mute,
            StripControl::Solo => self.solo = !self.solo,
            _ => {}
        }
    }
    /// Ganancia del trim en dB.
    #[must_use]
    pub fn gain_db(&self) -> f32 {
        (self.gain - 0.5) * 36.0
    }
    /// Ganancia de una banda EQ en dB.
    #[must_use]
    pub fn eq_db(value: f32) -> f32 {
        (value.clamp(0.0, 1.0) - 0.5) * 30.0
    }
    /// Fader en dB: taper cuadrático, 0.75 = 0 dB, fondo = -inf práctico.
    #[must_use]
    pub fn fader_db(&self) -> f32 {
        if self.fader <= 0.001 {
            return f32::NEG_INFINITY;
        }
        40.0 * (self.fader / 0.75).log10()
    }
    /// Ley de paneo de potencia constante: ganancias (L, R).
    #[must_use]
    pub fn pan_gains(&self) -> (f32, f32) {
        let a = self.pan.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2;
        (a.cos(), a.sin())
    }
    /// ¿Suena el canal dado si hay algún solo activo en la mesa?
    #[must_use]
    pub fn audible(&self, any_solo: bool) -> bool {
        !self.mute && (!any_solo || self.solo)
    }
    /// Ganancia lineal del fader (0,75 = unidad).
    #[must_use]
    pub fn fader_gain(&self) -> f32 {
        10f32.powf(self.fader_db() / 20.0).min(4.0)
    }
    /// Nivel efectivo de un send: pre ignora fader/mute de canal,
    /// post sigue al fader y se calla con mute.
    #[must_use]
    pub fn send_level(&self, send_b: bool) -> f32 {
        let (amount, pre) = if send_b {
            (self.send_b, self.send_pre_b)
        } else {
            (self.send_a, self.send_pre_a)
        };
        if pre {
            amount.clamp(0.0, 1.0)
        } else if self.mute {
            0.0
        } else {
            amount.clamp(0.0, 1.0) * self.fader_gain()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversions_and_solo_logic() {
        let mut ch = ChannelStrip::default();
        assert!(ch.fader_db().abs() < 0.01);
        assert_eq!(ch.gain_db(), 0.0);
        assert_eq!(ChannelStrip::eq_db(1.0), 15.0);
        let (l, r) = ch.pan_gains();
        assert!((l - r).abs() < 1e-6);
        ch.set(StripControl::Pan, 0.0);
        assert_eq!(ch.pan_gains(), (1.0, 0.0));
        assert!(ch.audible(false));
        assert!(!ch.audible(true));
        ch.toggle(StripControl::Solo);
        assert!(ch.audible(true));
        ch.toggle(StripControl::Mute);
        assert!(!ch.audible(true));
        ch.set(StripControl::Fader, 2.0);
        assert_eq!(ch.fader, 1.0);
    }
}
