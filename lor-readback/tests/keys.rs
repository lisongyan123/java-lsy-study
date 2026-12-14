use lor_recovered::{keys::*, records::*};

#[test]
fn mount_tags_match_the_table() {
    for (i, name) in MOUNT_FIELDS.iter().enumerate() {
        let key = MountKey::classify(name.as_bytes()).unwrap();
        assert_eq!(i, key as usize);
        assert_eq!(key.label(), *name);
    }
    assert_eq!(MountKey::classify(b"read_only"), Ok(MountKey::ReadOnly));
    assert_eq!(MountKey::classify(b"mounts"), Err(UnknownKey));
}

#[test]
fn meta_tags_match_the_table() {
    for (i, name) in SANDBOX_META_FIELDS.iter().enumerate() {
        let key = MetaKey::classify(name.as_bytes()).unwrap();
        assert_eq!(i, key as usize);
        assert_eq!(key.label(), *name);
    }
    assert_eq!(MetaKey::classify(b"workspace"), Ok(MetaKey::Workspace));
    assert_eq!(MetaKey::classify(b"mounts"), Ok(MetaKey::Mounts));
    assert_eq!(MetaKey::classify(b"host"), Err(UnknownKey));
}

#[test]
fn wrong_lengths_and_single_byte_changes() {
    for key in MOUNT_FIELDS.iter().chain(SANDBOX_META_FIELDS.iter()) {
        let original = key.as_bytes();
        let non_key = |s: &[u8]| {
            assert_eq!(MountKey::classify(s), Err(UnknownKey), "{s:?}");
            assert_eq!(MetaKey::classify(s), Err(UnknownKey), "{s:?}");
        };
        // 有些前缀本身也是键，例如 base_digest 的 base。
        for i in 0..original.len() {
            let mut modified = original.to_vec();
            modified[i] = 0xff;
            non_key(&modified);
        }
        non_key(key.to_ascii_uppercase().as_bytes());
        non_key(&[original, b"\0"].concat());
    }
    assert!(MountKey::classify(b"").is_err());
    assert!(MetaKey::classify(b"").is_err());
}
