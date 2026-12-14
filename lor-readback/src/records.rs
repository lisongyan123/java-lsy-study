//! 语义数据模型。字段名有二进制数据支持，类型、泛型和生命周期由本次重构选择。
//! 不定义原生 Rust ABI，不依赖内存布局，不反序列化真实用户数据。

/// CLI 和 supervisor 的静态数据中均可见这一字段序列。
pub const MOUNT_FIELDS: [&str; 4] = ["name", "host", "guest", "read_only"];

/// 实际运行时宿主字段有单独的路径编码逻辑，本库只用 UTF-8 测试文本表示。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mount<'a> {
    pub name: &'a str,
    pub host: &'a str,
    pub guest: &'a str,
    pub read_only: bool,
}

/// 只读展示序列化中出现的字段和值类别。未实现可发送的 RPC 或启动参数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldValue<'a> {
    Text(&'a str),
    HostPath(&'a str),
    Boolean(bool),
}

impl<'a> Mount<'a> {
    /// 结构定义含四个字段。写入对象时是否省略某个字段另见 `emitted_fields`。
    pub fn field_order(self) -> [(&'static str, FieldValue<'a>); 4] {
        use FieldValue::*;
        [
            (MOUNT_FIELDS[0], Text(self.name)),
            (MOUNT_FIELDS[1], HostPath(self.host)),
            (MOUNT_FIELDS[2], Text(self.guest)),
            (MOUNT_FIELDS[3], Boolean(self.read_only)),
        ]
    }

    /// CLI 的对象写入路径在 false 时不写第四个键。这里只返回语义字段。
    pub fn emitted_fields(self) -> impl ExactSizeIterator<Item = (&'static str, FieldValue<'a>)> {
        self.field_order()
            .into_iter()
            .take(3 + usize::from(self.read_only))
    }
}

/// 对象中同一只读标志出现多次。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DuplicateReadOnly;

/// 只模拟 supervisor 的对象解码分支对 read_only 的处理。
/// 输入是按顺序遇到、已经按布尔值解析的该键的所有值。其余字段与错误由上层处理。
pub fn observed_read_only(values: &[bool]) -> Result<bool, DuplicateReadOnly> {
    match values {
        [] => Ok(false),
        [flag] => Ok(*flag),
        _ => Err(DuplicateReadOnly),
    }
}

/// 对应反序列化器的 SandboxMeta 字段表。其中 workspace 和 mounts 是两个字段。
pub const SANDBOX_META_FIELDS: [&str; 13] = [
    "schema_version",
    "id",
    "workspace",
    "agent",
    "kernel",
    "initrd",
    "base",
    "base_digest",
    "created_at",
    "memory_mib",
    "cpus",
    "disk_mib",
    "mounts",
];

/// 无法确认原厂字段类型和可选性，明确用占位类型表示，不假定默认值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opaque;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxMeta<'a> {
    pub schema_version: Opaque,
    pub id: &'a str,
    pub workspace: &'a str,
    pub agent: &'a str,
    pub kernel: Opaque,
    pub initrd: Opaque,
    pub base: Opaque,
    pub base_digest: Opaque,
    pub created_at: Opaque,
    pub memory_mib: Opaque,
    pub cpus: Opaque,
    pub disk_mib: Opaque,
    pub mounts: &'a [Mount<'a>],
}

/// 运行时按 name 检索已经记录的项目。找不到时返回 None，绝不代造项目。
pub fn recorded_mount<'a>(items: &'a [Mount<'a>], name: &str) -> Option<&'a Mount<'a>> {
    items.iter().find(|m| m.name.as_bytes() == name.as_bytes())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventShape {
    pub variant: &'static str,
    pub wire_name: &'static str,
    pub fields: &'static [&'static str],
}

/// 三个事件的字段集合由两端反序列化分支、字段名长度与变体元素数交叉确定。
/// 字段排列不承诺等同原始声明顺序。事件出现与否需要运行证据。
pub const SHARE_EVENTS: [EventShape; 3] = [
    EventShape {
        variant: "WorkspaceMounted",
        wire_name: "workspace_mounted",
        fields: &["share_flags", "volume_type"],
    },
    EventShape {
        variant: "MountReady",
        wire_name: "mount_ready",
        fields: &["name", "guest", "read_only"],
    },
    EventShape {
        variant: "MountUnavailable",
        wire_name: "mount_unavailable",
        fields: &["name", "guest"],
    },
];
