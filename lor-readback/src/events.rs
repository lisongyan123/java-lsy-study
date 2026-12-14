//! 两个样本共有的 EventKind 名称与字段。只描述结构，未读取任何事件内容。
//! 变体和键名由二进制支持。字段顺序取 supervisor 的格式化分支。
//! Opaque 占位，不能推出底层字段类型、枚举判别值、ABI 或事件触发条件。
//! 两个名称表中 SecurityConfigTampered 的位置有差异，勿用顺序作编号。

use crate::records::{EventShape, Opaque};

/// 16 个变体的格式化路径没有字段，39 个带字段。用具名字段表达观察到的形状。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    RootPhaseStarted,
    OverlayAssembled,
    WorkspaceMounted {
        share_flags: Opaque,
        volume_type: Opaque,
    },
    MountReady {
        name: Opaque,
        guest: Opaque,
        read_only: Opaque,
    },
    MountUnavailable {
        name: Opaque,
        guest: Opaque,
    },
    ClockSynced,
    ConfigReasserted {
        file: Opaque,
        changed: Opaque,
    },
    SecurityConfigTampered {
        file: Opaque,
    },
    ListenerBound,
    CaptureInstalled {
        rule_count: Opaque,
        loopback_excluded: Opaque,
    },
    RootHookRan {
        name: Opaque,
        sha256: Opaque,
    },
    RootHookSkipped {
        name: Opaque,
        reason: Opaque,
    },
    PrivilegeDropped {
        uid: Opaque,
        guest_protocol: Opaque,
    },
    AgentStarted {
        program: Opaque,
    },
    AgentImage {
        agent_version: Opaque,
    },
    VmCreated {
        nic_count: Opaque,
        disk_count: Opaque,
        share_count: Opaque,
    },
    DiskAttached {
        role: Opaque,
        read_only: Opaque,
    },
    WorkspaceRejected {
        volume: Opaque,
        reason: Opaque,
    },
    VmRemoved,
    RelayOpened {
        via: Opaque,
        connection: Opaque,
        source_port: Opaque,
    },
    RelayClosed {
        connection: Opaque,
        bytes_up: Opaque,
        bytes_down: Opaque,
    },
    RelayRefused {
        connection: Opaque,
        reason: Opaque,
        proxy_check: Opaque,
    },
    CaptureRedirect,
    SupervisorStarted,
    SupervisorExited,
    LockAcquired,
    LockWaited,
    AutoStarted {
        trigger: Opaque,
    },
    HandshakeOk {
        client_version: Opaque,
        server_version: Opaque,
    },
    HandshakeRefused {
        client_version: Opaque,
        server_version: Opaque,
    },
    StartFailed {
        reason: Opaque,
    },
    SandboxCreated,
    SandboxStarted,
    SandboxStopped {
        reason: Opaque,
    },
    SandboxRemoved,
    BaseSelected {
        digest: Opaque,
    },
    WritableDiskCreated,
    WritableDiskDestroyed,
    BaseCollected {
        digest: Opaque,
    },
    BaseRetained {
        digest: Opaque,
        reason: Opaque,
    },
    RegistryChecked {
        result: Opaque,
    },
    TemplatePulled {
        digest: Opaque,
        bytes: Opaque,
        duration_ms: Opaque,
    },
    DigestVerified {
        digest: Opaque,
    },
    StaleWarningEmitted {
        base_age_days: Opaque,
    },
    AgentUnresolved,
    PackageInstallRequested {
        packages: Opaque,
    },
    ExecStarted {
        pid: Opaque,
        request: Opaque,
        program: Opaque,
        args: Opaque,
        cwd: Opaque,
        tty: Opaque,
        detached: Opaque,
        piped_stdin: Opaque,
    },
    ExecEnded {
        pid: Opaque,
        request: Opaque,
        outcome: Opaque,
        code: Opaque,
    },
    CommandStarted {
        pid: Opaque,
        ppid: Opaque,
        uid: Opaque,
        cwd: Opaque,
        program: Opaque,
        args: Opaque,
        success: Opaque,
        errno: Opaque,
        depth: Opaque,
        session_pid: Opaque,
        session_request: Opaque,
    },
    InputTyped {
        pid: Opaque,
        uid: Opaque,
        text: Opaque,
        session_pid: Opaque,
        session_request: Opaque,
    },
    TraceStarted {
        rules: Opaque,
        tty: Opaque,
        locked: Opaque,
    },
    TraceLost {
        reason: Opaque,
        count: Opaque,
    },
    TraceMissing {
        session_pid: Opaque,
        session_request: Opaque,
    },
    AuditLost {
        stream: Opaque,
        from_seq: Opaque,
        to_seq: Opaque,
    },
    EventsLost {
        stream: Opaque,
        reason: Opaque,
        count: Opaque,
        kinds: Opaque,
        from_time: Opaque,
        to_time: Opaque,
    },
}

// 每个分支显式匹配全部字段。在变体或字段名称变动时让编译器发现不一致。
macro_rules! shape_table {
    ($($variant:ident $( { $($field:ident),+ } )? => $wire:literal,)+) => {
        impl EventKind {
            /// 把本地占位记录映射到两份映像中的名称。
            pub const fn shape(&self) -> EventShape {
                match self {
                    $( Self::$variant $( { $($field: _),+ } )? => EventShape {
                        variant: stringify!($variant),
                        wire_name: $wire,
                        fields: &[$($(stringify!($field)),+)?],
                    }, )+
                }
            }
        }

        /// 便于检索与测试。顺序采用 CLI 侧的文本表。
        pub const EVENT_SHAPES: &[EventShape] = &[
            $( EventKind::$variant $( { $($field: Opaque),+ } )?.shape(), )+
        ];
    };
}

shape_table! {
    RootPhaseStarted => "root_phase_started",
    OverlayAssembled => "overlay_assembled",
    WorkspaceMounted { share_flags, volume_type } => "workspace_mounted",
    MountReady { name, guest, read_only } => "mount_ready",
    MountUnavailable { name, guest } => "mount_unavailable",
    ClockSynced => "clock_synced",
    ConfigReasserted { file, changed } => "config_reasserted",
    SecurityConfigTampered { file } => "security_config_tampered",
    ListenerBound => "listener_bound",
    CaptureInstalled { rule_count, loopback_excluded } => "capture_installed",
    RootHookRan { name, sha256 } => "root_hook_ran",
    RootHookSkipped { name, reason } => "root_hook_skipped",
    PrivilegeDropped { uid, guest_protocol } => "privilege_dropped",
    AgentStarted { program } => "agent_started",
    AgentImage { agent_version } => "agent_image",
    VmCreated { nic_count, disk_count, share_count } => "vm_created",
    DiskAttached { role, read_only } => "disk_attached",
    WorkspaceRejected { volume, reason } => "workspace_rejected",
    VmRemoved => "vm_removed",
    RelayOpened { via, connection, source_port } => "relay_opened",
    RelayClosed { connection, bytes_up, bytes_down } => "relay_closed",
    RelayRefused { connection, reason, proxy_check } => "relay_refused",
    CaptureRedirect => "capture_redirect",
    SupervisorStarted => "supervisor_started",
    SupervisorExited => "supervisor_exited",
    LockAcquired => "lock_acquired",
    LockWaited => "lock_waited",
    AutoStarted { trigger } => "auto_started",
    HandshakeOk { client_version, server_version } => "handshake_ok",
    HandshakeRefused { client_version, server_version } => "handshake_refused",
    StartFailed { reason } => "start_failed",
    SandboxCreated => "sandbox_created",
    SandboxStarted => "sandbox_started",
    SandboxStopped { reason } => "sandbox_stopped",
    SandboxRemoved => "sandbox_removed",
    BaseSelected { digest } => "base_selected",
    WritableDiskCreated => "writable_disk_created",
    WritableDiskDestroyed => "writable_disk_destroyed",
    BaseCollected { digest } => "base_collected",
    BaseRetained { digest, reason } => "base_retained",
    RegistryChecked { result } => "registry_checked",
    TemplatePulled { digest, bytes, duration_ms } => "template_pulled",
    DigestVerified { digest } => "digest_verified",
    StaleWarningEmitted { base_age_days } => "stale_warning_emitted",
    AgentUnresolved => "agent_unresolved",
    PackageInstallRequested { packages } => "package_install_requested",
    ExecStarted { pid, request, program, args, cwd, tty, detached, piped_stdin } => "exec_started",
    ExecEnded { pid, request, outcome, code } => "exec_ended",
    CommandStarted { pid, ppid, uid, cwd, program, args, success, errno, depth, session_pid, session_request } => "command_started",
    InputTyped { pid, uid, text, session_pid, session_request } => "input_typed",
    TraceStarted { rules, tty, locked } => "trace_started",
    TraceLost { reason, count } => "trace_lost",
    TraceMissing { session_pid, session_request } => "trace_missing",
    AuditLost { stream, from_seq, to_seq } => "audit_lost",
    EventsLost { stream, reason, count, kinds, from_time, to_time } => "events_lost",
}
