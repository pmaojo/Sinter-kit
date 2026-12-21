//! Pruebas de integración para `sinter-kit-plugin-host`:
//! escaneo, preflight + cuarentena persistente, sandbox (efecto dry-pass y
//! silencio en instrumento al fallar) e integración con `AppBuilder`.

use sinter_kit_app::{AppBuilder, AudioEngineProvider};
use sinter_kit_engine::AudioEffect;
use sinter_kit_plugin_host::{
    HostedPlugin, PluginBackend, PluginCategory, PluginDescriptor, PluginError, PluginFormat,
    PluginHost, PluginHostProvider, PreflightOutcome, PreflightProbe, Quarantine, SandboxConfig,
    SandboxState,
};
use std::path::{Path, PathBuf};

struct FakePlugin {
    desc: PluginDescriptor,
    gain: f32,
    panic_on_process: bool,
}

impl HostedPlugin for FakePlugin {
    fn descriptor(&self) -> &PluginDescriptor {
        &self.desc
    }
    fn prepare(&mut self, _sr: f32, _max_block: usize) {}
    fn process_audio(&mut self, left: &mut [f32], right: &mut [f32]) -> Result<(), String> {
        if self.panic_on_process {
            panic!("fallo simulado en plugin de terceros");
        }
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            *l *= self.gain;
            *r *= self.gain;
        }
        Ok(())
    }
    fn latency_samples(&self) -> usize {
        64
    }
}

struct FakeClapBackend {
    descs: Vec<PluginDescriptor>,
    panic_id: Option<String>,
}

impl PluginBackend for FakeClapBackend {
    fn format(&self) -> PluginFormat {
        PluginFormat::Clap
    }
    fn scan(&self, _path: &Path) -> Result<Vec<PluginDescriptor>, PluginError> {
        Ok(self.descs.clone())
    }
    fn instantiate(&self, desc: &PluginDescriptor) -> Result<Box<dyn HostedPlugin>, PluginError> {
        Ok(Box::new(FakePlugin {
            desc: desc.clone(),
            gain: 0.5,
            panic_on_process: self.panic_id.as_deref() == Some(desc.id.as_str()),
        }))
    }
}

struct RejectIdProbe(String);
impl PreflightProbe for RejectIdProbe {
    fn probe(&self, descriptor: &PluginDescriptor) -> PreflightOutcome {
        if descriptor.id == self.0 {
            PreflightOutcome::Failed("segfault simulado en preflight".into())
        } else {
            PreflightOutcome::Passed
        }
    }
}

fn desc(id: &str, category: PluginCategory) -> PluginDescriptor {
    PluginDescriptor {
        id: id.into(),
        name: id.into(),
        vendor: "ThirdParty".into(),
        format: PluginFormat::Clap,
        category,
        path: PathBuf::from(format!("/plugins/{id}.clap")),
    }
}

#[test]
fn preflight_quarantines_crashing_plugin_and_persists_json() {
    let mut host = PluginHost::new();
    host.register_backend(FakeClapBackend {
        descs: vec![
            desc("good.fx", PluginCategory::Effect),
            desc("bad.fx", PluginCategory::Effect),
        ],
        panic_id: None,
    });
    host.set_probe(RejectIdProbe("bad.fx".into()));
    host.scan_path(PluginFormat::Clap, Path::new("/plugins"))
        .unwrap();

    // El plugin malo falla en preflight y entra en cuarentena.
    let err = host.instantiate("bad.fx").err().unwrap();
    assert!(matches!(err, PluginError::PreflightFailed { .. }));
    assert!(host
        .quarantine()
        .is_quarantined(Path::new("/plugins/bad.fx.clap")));

    // Un segundo intento rechaza directamente por cuarentena sin re-ejecutar preflight.
    let err2 = host.instantiate("bad.fx").err().unwrap();
    assert!(matches!(err2, PluginError::Quarantined { .. }));

    // Persistencia JSON de la cuarentena.
    let tmp = std::env::temp_dir().join(format!("sinter_q_{}.json", std::process::id()));
    host.quarantine().save(&tmp).unwrap();
    let loaded = Quarantine::load(&tmp).unwrap();
    assert!(loaded.is_quarantined(Path::new("/plugins/bad.fx.clap")));
    let _ = std::fs::remove_file(&tmp);
}

#[test]
fn sandbox_isolates_effect_to_dry_and_instrument_to_silence() {
    let mut host = PluginHost::new();
    host.register_backend(FakeClapBackend {
        descs: vec![
            desc("crash.fx", PluginCategory::Effect),
            desc("crash.inst", PluginCategory::Instrument),
            desc("ok.fx", PluginCategory::Effect),
        ],
        panic_id: Some("crash.fx".into()),
    });
    host.set_probe(RejectIdProbe("none".into()));
    host.set_sandbox_config(SandboxConfig {
        bridge_latency_samples: 1024,
        isolate_faults: true,
    });
    host.scan_path(PluginFormat::Clap, Path::new("/plugins"))
        .unwrap();

    // Efecto sano: procesa y reporta latencia interna + puente sandbox.
    let mut ok = host.instantiate("ok.fx").unwrap();
    ok.prepare(48_000.0, 64);
    assert_eq!(AudioEffect::latency_samples(&ok), 64 + 1024);
    let mut l = [1.0f32; 4];
    let mut r = [1.0f32; 4];
    AudioEffect::process(&mut ok, &mut l, &mut r, 48_000.0);
    assert_eq!(l, [0.5; 4]);
    assert_eq!(ok.state(), SandboxState::Healthy);

    // Efecto que entra en pánico: restaura señal dry sin tumbar el proceso.
    let mut bad_fx = host.instantiate("crash.fx").unwrap();
    bad_fx.prepare(48_000.0, 64);
    let mut dl = [0.75f32; 4];
    let mut dr = [-0.25f32; 4];
    bad_fx.process_block(&mut dl, &mut dr);
    assert_eq!(bad_fx.state(), SandboxState::Faulted);
    assert_eq!(dl, [0.75; 4]);
    assert_eq!(dr, [-0.25; 4]);

    // Instrumento en estado Faulted: emite silencio.
    let mut host2 = PluginHost::new();
    host2.register_backend(FakeClapBackend {
        descs: vec![desc("crash.inst", PluginCategory::Instrument)],
        panic_id: Some("crash.inst".into()),
    });
    host2.set_probe(RejectIdProbe("none".into()));
    host2
        .scan_path(PluginFormat::Clap, Path::new("/plugins"))
        .unwrap();
    let mut bad_inst = host2.instantiate("crash.inst").unwrap();
    bad_inst.prepare(48_000.0, 64);
    let mut il = [0.9f32; 4];
    let mut ir = [0.9f32; 4];
    bad_inst.process_block(&mut il, &mut ir);
    assert_eq!(bad_inst.state(), SandboxState::Faulted);
    assert_eq!(il, [0.0; 4]);
    assert_eq!(ir, [0.0; 4]);

    // Integración como Service Provider en AppBuilder.
    let app = AppBuilder::new("DawConPlugins")
        .with(AudioEngineProvider::new())
        .with(PluginHostProvider::new().sandbox(true))
        .build()
        .unwrap();
    assert!(app.has_capability("plugin-host"));
}
