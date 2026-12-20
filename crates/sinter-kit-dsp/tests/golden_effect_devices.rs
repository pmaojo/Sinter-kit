//! Huellas golden de los 35 dispositivos de efecto: si un refactor
//! cambia el sonido de uno, este falla y lo nombra. Regenerar solo
//! con cambio intencionado:
//! `UPDATE_GOLDEN=1 cargo test -p sinter-kit-dsp --test golden_effect_devices`

use sinter_kit_dsp::{create_effect, effect_registry};
use sinter_kit_synth_api::{assert_golden_cases, fingerprint};

const SR: f32 = 48_000.0;

#[test]
fn effect_devices_match_golden() {
    let cases: Vec<(String, u64)> = effect_registry()
        .iter()
        .map(|def| {
            let mut dev = create_effect(def.id, SR).unwrap();
            let mut samples = Vec::with_capacity(24_000);
            for i in 0..24_000 {
                let t = i as f32 / SR;
                let freq = 80.0 * 60f32.powf(t * 2.0);
                let mut x = 0.7 * (2.0 * std::f32::consts::PI * freq * t).sin();
                if i % 6_000 == 0 {
                    x += 0.9;
                }
                let (l, r) = dev.process((x, x * 0.8));
                samples.push(l);
                samples.push(r);
            }
            (def.id.to_string(), fingerprint(&samples))
        })
        .collect();
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/golden/effect_devices.txt"
    );
    assert_golden_cases(&cases, path);
}
