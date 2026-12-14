use lor_recovered::{catalog::*, cli::*, lifecycle::*, mount::*, records::*};

fn item<'a>(name: &'a str, guest: &'a str, ro: bool) -> Mount<'a> {
    Mount {
        name,
        host: "synthetic-host",
        guest,
        read_only: ro,
    }
}

fn encoded_size(mounts: &[Mount<'_>]) -> usize {
    let items = mounts
        .iter()
        .map(|m| {
            format!(
                "{}:{}{}",
                m.name,
                m.guest,
                if m.read_only { ":ro" } else { "" }
            )
        })
        .collect::<Vec<_>>();
    items.join(",").len()
}

#[test]
fn literal_record_fields() {
    assert_eq!(MOUNT_FIELDS, ["name", "host", "guest", "read_only"]);
    assert_eq!(SANDBOX_META_FIELDS.len(), 13);
    assert_eq!(SANDBOX_META_FIELDS[2], "workspace");
    assert_eq!(SANDBOX_META_FIELDS[12], "mounts");
    let fields = item("a", "/mnt/a", true).field_order();
    assert_eq!(fields.map(|x| x.0), MOUNT_FIELDS);
    assert_eq!(fields[1].1, FieldValue::HostPath("synthetic-host"));
    assert_eq!(fields[3].1, FieldValue::Boolean(true));
}

#[test]
fn optional_flag_has_a_different_wire_shape() {
    for read_only in [false, true] {
        let value = item("docs", "/mnt/docs", read_only);
        let fields = value.emitted_fields().collect::<Vec<_>>();
        let n = if read_only { 4 } else { 3 };
        assert_eq!(fields, &value.field_order()[..n]);
        assert_eq!(fields.len(), n);
        let flags = fields
            .iter()
            .filter_map(|f| match f.1 {
                FieldValue::Boolean(b) => Some(b),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(observed_read_only(&flags), Ok(read_only));
    }
    assert_eq!(observed_read_only(&[false]), Ok(false));
    assert_eq!(observed_read_only(&[false, true]), Err(DuplicateReadOnly));
    assert_eq!(observed_read_only(&[true, true]), Err(DuplicateReadOnly));
}

#[test]
fn record_lookup_by_exact_name() {
    let items = [item("aaa", "/mnt/aaa", true), item("aa", "/mnt/aa", false)];
    assert_eq!(recorded_mount(&items, "aa"), Some(&items[1]));
    assert_eq!(recorded_mount(&items, "AA"), None);
    assert_eq!(recorded_mount(&items, "missing"), None);
    assert_eq!(recorded_mount(&[], "aa"), None);
}

#[test]
fn empty_single_and_pair_lengths() {
    assert_eq!(mount_list_bytes(&[]), 0);
    let x = item("data", "/mnt/data", true);
    let y = item("data", "/mnt/data", false);
    assert_eq!(mount_list_bytes(&[x]), 17);
    assert_eq!(mount_list_bytes(&[y]), 14);
    assert_eq!(mount_list_bytes(&[x, y]), 32);
}

#[test]
fn host_not_in_list_and_utf8_is_bytes() {
    let mut m = item("a", "/mnt/字", true);
    assert_eq!(mount_list_bytes(&[m]), 13);
    let before = mount_list_bytes(&[m]);
    m.host = "a much longer synthetic path for the same guest";
    assert_eq!(mount_list_bytes(&[m]), before);
}

#[test]
fn count_regimes_and_read_only_masks() {
    for n in 0..=40 {
        for mask in 0u32..=255 {
            let list = (0..n)
                .map(|i| {
                    let name = if i % 2 == 0 { "t" } else { "docs.2" };
                    let guest = ["/mnt/a", "/mnt/文本", "/home/agent/demo", "/mnt/🦀"][i % 4];
                    item(name, guest, (mask >> (i % 8)) & 1 != 0)
                })
                .collect::<Vec<_>>();
            let expected = encoded_size(&list);
            assert_eq!(mount_list_bytes(&list), expected, "n={n}, mask={mask}");
            assert_eq!(
                mount_list_bytes_paired(&list),
                expected,
                "n={n}, mask={mask}"
            );
        }
    }
}

#[test]
fn length_boundary_arithmetic() {
    assert_eq!(OBSERVED_LIMITS.extra_mounts, 32);
    assert_eq!(OBSERVED_LIMITS.kernel_command_line_bytes, 2047);
    for b in [1599, 1600, 1601] {
        let path = format!("/mnt/{}", "x".repeat(b - 10));
        let v = [item("a", &path, true)];
        assert_eq!(encoded_size(&v), b);
        assert_eq!(mount_list_bytes_paired(&v), b);
        assert_eq!(mount_list_bytes(&v) > OBSERVED_LIMITS.list_bytes, b == 1601);
    }
}

#[test]
fn syntax_of_share_names() {
    assert_eq!(
        check_share_name("workspace"),
        Err(NameProblem::ReservedWorkspace)
    );
    for invalid in [
        "",
        ".",
        "..",
        "...",
        "bad=name",
        "name,other",
        "/x",
        "a b",
        "数据",
    ] {
        assert_eq!(
            check_share_name(invalid),
            Err(NameProblem::Invalid),
            "{invalid}"
        );
    }
    for valid in ["_", "-", "a.b", "docs-01", "A_42", ".a"] {
        assert_eq!(check_share_name(valid), Ok(()));
    }
    assert!(check_share_name(&"x".repeat(64)).is_ok());
    assert!(check_share_name(&"x".repeat(65)).is_err());
}

#[test]
fn guest_text_normalization() {
    for (raw, expected) in [
        ("", ""),
        ("/", "/"),
        ("///", "/"),
        (r"\mnt\docs\", "/mnt/docs"),
        ("//mnt//data/./tmp/../docs/", "/mnt/data/docs"),
        ("temp///", "temp"),
        ("/mnt/测试//文件", "/mnt/测试/文件"),
    ] {
        assert_eq!(normalize_guest(raw), expected, "{raw:?}");
        assert_eq!(normalize_guest(expected), expected);
    }
}

#[test]
fn default_name_uses_components() {
    assert_eq!(
        derive_name_from_normalized("/mnt/data").unwrap(),
        "mnt-data"
    );
    assert_eq!(
        derive_name_from_normalized("/home/agent/docs").unwrap(),
        "home-agent-docs"
    );
    assert!(derive_name_from_normalized("/mnt/测试").is_err());
}

#[test]
fn scan_preserves_agent_arguments() {
    let argv = [
        "shell",
        "-w",
        "w",
        "--mount",
        "a",
        "--mount",
        "b",
        "--",
        "--workspace",
        "opaque",
    ];
    assert_eq!(
        scan_run(&argv).unwrap(),
        vec![
            RunToken::Other("shell"),
            RunToken::Workspace("w"),
            RunToken::ExtraMount("a"),
            RunToken::ExtraMount("b"),
            RunToken::AgentArgs(&["--workspace", "opaque"])
        ]
    );
    assert_eq!(scan_run(&["--workspace"]), Err(ParseProblem::MissingValue));
    assert_eq!(scan_run(&["--mount"]), Err(ParseProblem::MissingValue));
    assert!(scan_run(&[]).unwrap().is_empty());
}

#[test]
fn equivalent_mount_spellings() {
    let short = short_spec(r"C:\workspace\docs:/mnt/docs:ro").unwrap();
    for s in [
        r"src=C:\workspace\docs,dst=/mnt/docs,ro",
        r"type=bind,source=C:\workspace\docs,target=/mnt/docs,readonly",
        r"source=C:\workspace\docs,destination=/mnt/docs,ro",
    ] {
        assert_eq!(named_spec(s).unwrap(), short);
    }
    assert!(short.read_only);
    assert_eq!(short.host, r"C:\workspace\docs");
    assert_eq!(short.guest, "/mnt/docs");
}

#[test]
fn unmodeled_input_is_explicit() {
    assert!(named_spec("src=a,src=b,dst=/mnt/t").is_err());
    assert!(named_spec("src=a,dst=/mnt/t,other").is_err());
    assert!(named_spec("src=a").is_err());
    assert!(short_spec("missing").is_err());
    assert!(short_spec(r"C:\workspace\docs").is_err());
}

#[test]
fn policy_catalog_and_cli_errors() {
    let [host, guest] = mount_policies();
    assert_eq!(host.checkpoints.len(), 5);
    assert_eq!(guest.checkpoints, &host.checkpoints[2..]);
    assert_eq!(host.refusals.len(), 2);
    assert_eq!(guest.refusals.len(), 3);
    assert_eq!(policy_by_name("permitted-sandbox-roots"), Some(guest));
    assert!(policy_by_name("unknown").is_none());
    let mut names = std::collections::BTreeSet::new();
    for r in host.refusals.iter().chain(guest.refusals) {
        assert_eq!(r.cli_exit_code(), 77);
        assert!(names.insert(r.rule()));
    }
}

#[test]
fn shared_boot_outline_and_online_unknowns() {
    use Step::*;
    let new = outline(Route::CreateWithMounts);
    let restart = outline(Route::Restart);
    assert!(new.ends_with(&restart[1..]));
    let position = |step| restart.iter().position(|x| x.1 == step).unwrap();
    assert!(position(ReviewLaunch) < position(ParseSupervisorInput));
    assert!(position(InspectEachHostAndGuest) < position(CreateVm));
    assert!(position(CreateVm) < position(StartVm));
    let online = outline(Route::AddWhileRunning);
    assert!(!online.iter().any(|x| x.1 == StartVm));
    assert!(online.contains(&Observation(
        Component::Supervisor,
        VerifyOnlineAuthorization,
        Evidence::Unresolved
    )));
    assert!(online.contains(&Observation(
        Component::Guest,
        ConfirmGuestVisibility,
        Evidence::Unresolved
    )));
}
