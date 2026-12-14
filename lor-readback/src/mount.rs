//! 挂载项的局部纯函数。输入均为合成、已拆分的文字字段。
//! 路径整理、名称语法或长度计算的成功不表示目录可以共享。

use crate::records::Mount;

/// 在宿主构造的来宾列表中，只有名称、来宾目标和只读后缀参加计数。
/// 从两个样本中相同的标量尾项和双项循环还原。
pub fn mount_list_bytes(mounts: &[Mount<'_>]) -> usize {
    let per_item: usize = mounts
        .iter()
        .map(|m| m.name.len() + 1 + m.guest.len() + if m.read_only { 3 } else { 0 })
        .sum();
    per_item + mounts.len().saturating_sub(1)
}

/// 独立保留 x64 优化器每次处理两个条目的结构，便于与反编译稿逐项对照。
/// 使用本地语义模型的字段，绝不读取目标进程或复用二进制机器码。
pub fn mount_list_bytes_paired(mounts: &[Mount<'_>]) -> usize {
    let mut it = mounts.chunks_exact(2);
    let mut n = 0usize;
    for pair in &mut it {
        let (left, right) = (pair[0], pair[1]);
        n += left.name.len() + left.guest.len() + 3 * usize::from(left.read_only);
        n += right.name.len() + right.guest.len() + 3 * usize::from(right.read_only);
        n += 2;
    }
    if let [last] = it.remainder() {
        n += 1 + last.name.len() + last.guest.len() + 3 * usize::from(last.read_only);
    }
    n + mounts.len().saturating_sub(1)
}

/// 来宾目录的词法整理。仅用于阅读和单元测试，不进行宿主路径解析。
/// 取自替换分隔符、首字节分支、按段扫描、点段处理与连接操作。
pub fn normalize_guest(raw: &str) -> String {
    let path = raw.replace('\\', "/");
    if !path.starts_with('/') {
        // 此分支只是字符串处理。相对路径仍需要上层语法检查。
        return path.trim_end_matches('/').to_owned();
    }
    let mut components = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                components.pop();
            }
            _ => components.push(part),
        }
    }
    format!("/{}", components.join("/"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameProblem {
    ReservedWorkspace,
    Invalid,
}

/// 对照名称检查例程。原始错误携带的分配信息在本重构中省略。
pub fn check_share_name(name: &str) -> Result<(), NameProblem> {
    if name == "workspace" {
        return Err(NameProblem::ReservedWorkspace);
    }
    let legal = name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_'));
    if !(1..=64).contains(&name.len()) || !legal || name.bytes().all(|b| b == b'.') {
        return Err(NameProblem::Invalid);
    }
    Ok(())
}

/// 输入必须是上游已经处理过的目标。该函数只模拟自动命名部分。
pub fn derive_name_from_normalized(guest: &str) -> Result<String, NameProblem> {
    let name = guest.trim_start_matches('/').replace('/', "-");
    check_share_name(&name)?;
    Ok(name)
}
