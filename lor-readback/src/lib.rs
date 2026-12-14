//! Lorica 0.28.0 目录共享逻辑的局部逆向重构。
//!
//! `mount` 是从指令和格式串还原的纯计算。`records` 和 `catalog` 整理数据。
//! `cli` 是语法子集。`lifecycle` 是控制流索引，保留未证实的步骤。
//! 这里没有运行原程序、创建虚拟机、修改记录或授予访问权限的实现。
//! 代码中的标识符是便于阅读的命名，不表示恢复了调试符号。

#![forbid(unsafe_code)]

pub mod catalog;
pub mod cli;
pub mod events;
pub mod keys;
pub mod lifecycle;
pub mod mount;
pub mod projection;
pub mod records;
