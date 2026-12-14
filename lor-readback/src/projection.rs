//! 让读者观察形状变化的本地表示。这里不会生成进程参数或访问文件系统。
//! Token 是本工程的阅读辅助类型。只重构对象写入的成功分支。

use crate::records::{FieldValue, Mount};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token<'a> {
    BeginList,
    BeginItem,
    Key(&'static str),
    Colon,
    Value(FieldValue<'a>),
    Comma,
    EndItem,
    EndList,
}

/// 参考 CLI 中的对象、数组和字段写入例程。展示字段选择、括号与分隔符。
/// 保留 HostPath 类型，避免假设普通 UTF-8 文本能表示所有 Windows 路径。
pub fn write_trace<'a>(mounts: &[Mount<'a>]) -> Vec<Token<'a>> {
    use Token::*;
    let mut trace = vec![BeginList];
    for (i, mount) in mounts.iter().enumerate() {
        if i != 0 {
            trace.push(Comma);
        }
        trace.push(BeginItem);
        for (j, (key, value)) in mount.emitted_fields().enumerate() {
            if j != 0 {
                trace.push(Comma);
            }
            trace.extend([Key(key), Colon, Value(value)]);
        }
        trace.push(EndItem);
    }
    trace.push(EndList);
    trace
}

/// 与 supervisor 的单项格式化相对应。只输出单项示例，不组装启动请求。
pub fn item_display(mount: Mount<'_>) -> String {
    let suffix = if mount.read_only { ":ro" } else { "" };
    format!("{}:{}{}", mount.name, mount.guest, suffix)
}

/// supervisor 的复制分支还可见宿主路径内的一字节附加状态，其含义未推定。
/// 仅保留四个已知字段，不声称原类型使用 String 或 Option。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountSnapshot {
    pub name: String,
    pub host: String,
    pub guest: String,
    pub read_only: bool,
}

pub fn snapshot(input: Option<&Mount<'_>>) -> Option<MountSnapshot> {
    input.map(|m| MountSnapshot {
        name: m.name.to_owned(),
        host: m.host.to_owned(),
        guest: m.guest.to_owned(),
        read_only: m.read_only,
    })
}
