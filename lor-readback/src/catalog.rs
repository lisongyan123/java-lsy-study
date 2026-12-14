//! CLI 含两份静态策略表。这里仅整理与目录共享相关的显示数据，不实施真实授权。
//! supervisor 另有启动检查，没有发现这些策略名和拒绝名。
//! 这些标签、规则名与检查点有 PE 数据证据。枚举名和切片组织是阅读用的。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountRefusal {
    WorkspaceOutside,
    HostOutside,
    GuestOutside,
    CountExceeded,
    ListTooLong,
}

impl MountRefusal {
    /// CLI 的四个错误类别对应五个拒绝名，其中来源类按上下文细分。
    pub const fn rule(self) -> &'static str {
        match self {
            Self::WorkspaceOutside => "workspace-outside-permitted-root",
            Self::HostOutside => "mount-outside-permitted-root",
            Self::GuestOutside => "target-outside-permitted-root",
            Self::CountExceeded => "mount-count-over-limit",
            Self::ListTooLong => "mount-list-too-long",
        }
    }

    /// 数据仅适用于本样本 CLI 的挂载策略拒绝。
    pub const fn cli_exit_code(self) -> u8 {
        77
    }
}

/// 原始记录有四段文字。保留空串，避免误认为每个检查点只有一个名称。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkpoint(
    pub &'static str,
    pub &'static str,
    pub &'static str,
    pub &'static str,
);

pub static HOST_CHECKPOINTS: [Checkpoint; 5] = [
    Checkpoint(
        "lor run -w <dir>",
        "",
        "choosing a workspace",
        "while the sandbox is created",
    ),
    Checkpoint(
        "lor run",
        "the current directory, when it becomes the workspace",
        "choosing a workspace",
        "the current folder, when it becomes the workspace",
    ),
    Checkpoint(
        "lor run --mount",
        "",
        "adding a mount",
        "while the sandbox is created",
    ),
    Checkpoint(
        "lor mount add",
        "",
        "adding a mount",
        "to a sandbox that already exists",
    ),
    Checkpoint(
        "every boot",
        "before the shares are published",
        "every start",
        "before the folders are shared",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PolicyInfo {
    pub id: &'static str,
    pub description: &'static str,
    pub origin: &'static str,
    pub checkpoints: &'static [Checkpoint],
    pub refusals: &'static [MountRefusal],
}

/// 只展示策略描述。模板注册表策略与本次工作区问题无关。
pub fn mount_policies() -> [PolicyInfo; 2] {
    use MountRefusal::*;
    let origin = "compiled in — no file, no registry, no environment variable";
    [
        PolicyInfo {
            id: "permitted-host-roots",
            description: "where on the host a mount may come from",
            origin,
            checkpoints: &HOST_CHECKPOINTS,
            refusals: &[WorkspaceOutside, HostOutside],
        },
        PolicyInfo {
            id: "permitted-sandbox-roots",
            description: "where in the sandbox a mount may go",
            origin,
            checkpoints: &HOST_CHECKPOINTS[2..],
            refusals: &[GuestOutside, CountExceeded, ListTooLong],
        },
    ]
}

pub fn policy_by_name(name: &str) -> Option<PolicyInfo> {
    mount_policies().into_iter().find(|entry| entry.id == name)
}

/// 两份映像的固定文本。此处只展示取值，没有操作宿主的接口。
pub const HOST_ROOT_LITERAL: &str = r"C:\workspace";
pub const EXTRA_GUEST_ROOT_LITERALS: [&str; 2] = ["/mnt", "/home/agent"];
pub const WORKSPACE_TARGET: &str = "/workspace";

/// 容量证据。完整内核命令行与额外挂载列表有不同的上限。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservedLimits {
    pub extra_mounts: usize,
    pub list_bytes: usize,
    pub kernel_command_line_bytes: usize,
}

pub const OBSERVED_LIMITS: ObservedLimits = ObservedLimits {
    extra_mounts: 32,
    list_bytes: 1600,
    kernel_command_line_bytes: 2047,
};
