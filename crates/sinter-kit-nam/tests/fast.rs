#![cfg(all(
    feature = "fast",
    any(
        target_arch = "aarch64",
        all(target_arch = "x86_64", target_feature = "avx2")
    )
))]
use sinter_kit_nam::FastNamAmp;

#[test]
fn fast_backend_loads_and_processes() {
    // Modelo Linear identidad: el backend rápido también cubre lo que el
    // propio rechaza (ConvNet/Linear/FiLM).
    let json = br#"{"version":"0.7.0","architecture":"Linear",
        "config":{"receptive_field":1,"bias":false},"weights":[1.0]}"#;
    let mut amp = FastNamAmp::from_bytes(json, "inline.nam").unwrap();
    assert_eq!(amp.architecture(), "Linear");
    let mut buf = [0.25f32; 128];
    amp.process_in_place(&mut buf);
    assert!(buf.iter().all(|v| v.is_finite()));
    amp.set_bypass(true);
    let mut buf = [0.5f32; 16];
    amp.process_in_place(&mut buf);
    assert_eq!(buf, [0.5; 16]);
}

#[test]
fn nam_amp_usa_fast_por_defecto() {
    // Sin tocar features: NamAmp despacha al backend rápido donde compila.
    let json = r#"{"version":"0.7.0","architecture":"Linear",
        "config":{"receptive_field":1,"bias":false},"weights":[1.0]}"#;
    let mut amp = sinter_kit_nam::NamAmp::from_json(json, 1.0).unwrap();
    assert_eq!(amp.backend(), "fast");
    let mut buf = [0.25f32; 128];
    amp.process_in_place(&mut buf);
    assert!(buf.iter().all(|v| v.is_finite()));
}
