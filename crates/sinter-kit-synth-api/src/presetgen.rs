//! Generador determinista de bancos de presets de fábrica.
//!
//! Cada motor describe unas cuantas *familias* (pad, bajo, campana...) con rangos de parámetros
//! musicalmente razonables; el generador siembra un RNG fijo, rellena cada familia con variantes
//! y les pone nombre único. Se ejecuta una sola vez al construir el banco (nunca en el hilo de
//! audio) y reserva los textos hasta el final del proceso,

use crate::FactoryPreset;

/// Xorshift pequeño y reproducible.
#[derive(Debug)]
pub struct Rng(u64);

impl Rng {
    /// Crea el RNG con una semilla (cualquier valor; 0 se corrige).
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    /// Siguiente valor en `[0, 1)`.
    pub fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
    }

    /// Valor uniforme en `[lo, hi]`.
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    /// Elige un elemento.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[((self.unit() * items.len() as f32) as usize).min(items.len() - 1)]
    }

    /// `true` con probabilidad `p`.
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
}

/// Adjetivos comunes a todas las familias para dar nombre a las variantes.
pub const ADJECTIVES: &[&str] = &[
    "Amber",
    "Glass",
    "Velvet",
    "Frozen",
    "Silent",
    "Golden",
    "Hollow",
    "Distant",
    "Burning",
    "Lunar",
    "Solar",
    "Misty",
    "Electric",
    "Ancient",
    "Neon",
    "Slow",
    "Wide",
    "Tiny",
    "Giant",
    "Dusty",
    "Crystal",
    "Midnight",
    "Dawn",
    "Sacred",
    "Wild",
    "Soft",
    "Brittle",
    "Silk",
    "Iron",
    "Copper",
    "Paper",
    "Salt",
    "Ember",
    "Coral",
    "Arctic",
    "Desert",
    "Forest",
    "Ocean",
    "Cosmic",
    "Tidal",
    "Hidden",
    "Floating",
    "Falling",
    "Rising",
    "Broken",
    "Gentle",
    "Raw",
    "Polar",
    "Violet",
    "Jade",
    "Opal",
    "Onyx",
    "Pearl",
    "Ivory",
    "Smoky",
    "Shimmering",
    "Drifting",
    "Whispering",
    "Spinning",
    "Bright",
];

/// Una familia de presets: categoría, sustantivos para los nombres y cuántas variantes crear.
#[derive(Debug)]
pub struct Family {
    /// Categoría mostrada en el selector.
    pub category: &'static str,
    /// Sustantivos con los que se nombran las variantes.
    pub nouns: &'static [&'static str],
    /// Variantes a generar.
    pub count: usize,
}

/// Genera el banco. `fill(familia, rng)` devuelve los valores de una variante de esa familia.
///
/// Los textos y valores se filtran (`Box::leak`) a `'static`: se llama una
/// vez al construir el banco, nunca en el hilo de audio.
pub fn generate(
    families: &[Family],
    seed: u64,
    mut fill: impl FnMut(usize, &mut Rng) -> Vec<(&'static str, f32)>,
) -> &'static [FactoryPreset] {
    let mut rng = Rng::new(seed);
    let mut used = std::collections::HashSet::new();
    let mut list = Vec::new();
    for (fi, fam) in families.iter().enumerate() {
        for k in 0..fam.count {
            let mut name = String::new();
            for attempt in 0..32 {
                let adj = *rng.pick(ADJECTIVES);
                let noun = *rng.pick(fam.nouns);
                name = if attempt < 16 {
                    format!("{adj} {noun}")
                } else {
                    format!("{adj} {noun} {}", k + 1)
                };
                if used.insert(name.clone()) {
                    break;
                }
            }
            if !used.contains(&name) || list.iter().any(|p: &FactoryPreset| p.name == name) {
                name = format!("{name} #{}", list.len() + 1);
            }
            let values: Vec<(&'static str, f32)> = fill(fi, &mut rng)
                .into_iter()
                .map(|(n, v)| (n, (v * 1000.0).round() / 1000.0))
                .collect();
            list.push(FactoryPreset {
                name: Box::leak(name.into_boxed_str()),
                category: fam.category,
                values: Box::leak(values.into_boxed_slice()),
            });
        }
    }
    Box::leak(list.into_boxed_slice())
}
