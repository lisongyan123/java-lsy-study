//! 两个样本中都有对应的对象键识别例程。
//! 以字节切片匹配表达长度分派、短整数比较和尾部比较。成功标签是函数内部的索引。
//! 这里不对真实文件做解析，也不把标签当作磁盘或协议上的枚举编号。

use crate::records::{MOUNT_FIELDS, SANDBOX_META_FIELDS};

/// 原例程产生带上下文的错误。这里仅保留失败类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownKey;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountKey {
    Name = 0,
    Host = 1,
    Guest = 2,
    ReadOnly = 3,
}

impl MountKey {
    /// 对应两端相同的四路字段分类。
    pub fn classify(input: &[u8]) -> Result<Self, UnknownKey> {
        Ok(match input {
            b"name" => Self::Name,
            b"host" => Self::Host,
            b"guest" => Self::Guest,
            b"read_only" => Self::ReadOnly,
            _ => return Err(UnknownKey),
        })
    }

    pub const fn label(self) -> &'static str {
        MOUNT_FIELDS[self as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaKey {
    SchemaVersion = 0,
    Id = 1,
    Workspace = 2,
    Agent = 3,
    Kernel = 4,
    Initrd = 5,
    Base = 6,
    BaseDigest = 7,
    CreatedAt = 8,
    MemoryMib = 9,
    Cpus = 10,
    DiskMib = 11,
    Mounts = 12,
}

impl MetaKey {
    /// x64 从字节数减二后按跳转表分派。以下依长度列出相同的可识别键。
    pub fn classify(input: &[u8]) -> Result<Self, UnknownKey> {
        Ok(match input {
            b"id" => Self::Id,
            b"base" => Self::Base,
            b"cpus" => Self::Cpus,
            b"agent" => Self::Agent,
            b"kernel" => Self::Kernel,
            b"initrd" => Self::Initrd,
            b"mounts" => Self::Mounts,
            b"disk_mib" => Self::DiskMib,
            b"workspace" => Self::Workspace,
            b"created_at" => Self::CreatedAt,
            b"memory_mib" => Self::MemoryMib,
            b"base_digest" => Self::BaseDigest,
            b"schema_version" => Self::SchemaVersion,
            _ => return Err(UnknownKey),
        })
    }

    pub const fn label(self) -> &'static str {
        SANDBOX_META_FIELDS[self as usize]
    }
}
