use super::*;

#[test]
fn parse_and_serialize_round_trip() {
    let msg = MidiMessage::NoteOn {
        channel: 2,
        note: 60,
        velocity: 100,
    };
    assert_eq!(MidiMessage::parse(&msg.to_bytes()), Some(msg));
    assert_eq!(
        MidiMessage::parse(&[0x90, 60, 0]),
        Some(MidiMessage::NoteOff {
            channel: 0,
            note: 60,
            velocity: 0
        })
    );
    let bend = MidiMessage::PitchBend {
        channel: 0,
        value: -8192,
    };
    assert_eq!(MidiMessage::parse(&bend.to_bytes()), Some(bend));
    assert_eq!(MidiMessage::parse(&[0xF8]), None, "reloj de sistema fuera");
    assert_eq!(MidiMessage::parse(&[0x90, 60]), None, "truncado fuera");
}

#[test]
fn route_filters_remaps_transposes() {
    let route = MidiRoute {
        input_channel: Some(0),
        output_channel: Some(5),
        transpose: 12,
    };
    let msg = MidiMessage::NoteOn {
        channel: 0,
        note: 60,
        velocity: 90,
    };
    assert_eq!(
        route.apply(msg),
        Some(MidiMessage::NoteOn {
            channel: 5,
            note: 72,
            velocity: 90
        })
    );
    assert_eq!(
        route.apply(MidiMessage::NoteOn {
            channel: 1,
            note: 60,
            velocity: 90
        }),
        None
    );
    assert_eq!(
        route.apply(MidiMessage::NoteOn {
            channel: 0,
            note: 120,
            velocity: 90
        }),
        None
    );
}

#[test]
fn learn_assigns_next_cc() {
    let mut learn = MidiLearn::new();
    learn.learn_next("filter.cutoff");
    let cc = MidiMessage::ControlChange {
        channel: 0,
        cc: 74,
        value: 127,
    };
    assert_eq!(learn.handle(cc), Some(("filter.cutoff".into(), 1.0)));
    assert!(!learn.is_learning());
    assert_eq!(learn.binding(0, 74), Some("filter.cutoff"));
    learn.learn_next("filter.cutoff");
    learn.handle(MidiMessage::ControlChange {
        channel: 0,
        cc: 71,
        value: 0,
    });
    assert_eq!(learn.binding(0, 74), None, "reasignar mueve el binding");
    assert_eq!(learn.binding(0, 71), Some("filter.cutoff"));
}
