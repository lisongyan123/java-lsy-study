use lor_recovered::{
    events::{EventKind, EVENT_SHAPES},
    records::{Opaque, SHARE_EVENTS},
};
use std::collections::BTreeSet;

#[test]
fn distinct_event_and_field_names() {
    assert_eq!(EVENT_SHAPES.len(), 55);
    let mut variant_names = BTreeSet::new();
    let mut wire_names = BTreeSet::new();
    for e in EVENT_SHAPES {
        assert!(variant_names.insert(e.variant));
        assert!(wire_names.insert(e.wire_name));
        assert_eq!(e.wire_name.replace('_', ""), e.variant.to_ascii_lowercase());
        assert_eq!(
            e.fields.iter().collect::<BTreeSet<_>>().len(),
            e.fields.len()
        );
    }
    assert_eq!(
        EVENT_SHAPES.iter().filter(|e| e.fields.is_empty()).count(),
        16
    );
    assert_eq!(
        EVENT_SHAPES.iter().map(|e| e.fields.len()).sum::<usize>(),
        98
    );
}

#[test]
fn share_records_keep_separate_shapes() {
    let mounted = EventKind::WorkspaceMounted {
        share_flags: Opaque,
        volume_type: Opaque,
    };
    let ready = EventKind::MountReady {
        name: Opaque,
        guest: Opaque,
        read_only: Opaque,
    };
    let unavailable = EventKind::MountUnavailable {
        name: Opaque,
        guest: Opaque,
    };
    assert_eq!(
        [mounted.shape(), ready.shape(), unavailable.shape()],
        SHARE_EVENTS
    );
    for e in &SHARE_EVENTS {
        assert!(EVENT_SHAPES.contains(e));
    }
    assert_eq!(
        EventKind::WorkspaceRejected {
            volume: Opaque,
            reason: Opaque
        }
        .shape()
        .fields,
        ["volume", "reason"]
    );
    assert_eq!(
        EventKind::VmCreated {
            nic_count: Opaque,
            disk_count: Opaque,
            share_count: Opaque
        }
        .shape()
        .fields,
        ["nic_count", "disk_count", "share_count"]
    );
}

#[test]
fn three_additional_debug_shapes() {
    assert_eq!(
        EventKind::AgentStarted { program: Opaque }.shape().fields,
        ["program"]
    );
    assert_eq!(
        EventKind::SandboxStopped { reason: Opaque }.shape().fields,
        ["reason"]
    );
    let last = EVENT_SHAPES
        .iter()
        .find(|e| e.wire_name == "events_lost")
        .unwrap();
    assert_eq!(
        last.fields,
        ["stream", "reason", "count", "kinds", "from_time", "to_time"]
    );
    assert_eq!(EventKind::ClockSynced.shape().fields.len(), 0);
}
