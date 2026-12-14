//! 命令行语法的可读子集。只拆分内存中的参数，不查询主机文件系统。
//! 未还原的分支返回错误或保留为 Other。不能把解析成功视作共享授权。

/// 来源是 CLI 帮助、动词分派和字面量。仅列与本次分析相关的顶层名称。
pub const VERBS: &[&str] = &[
    "run", "exec", "ls", "stop", "rm", "template", "cp", "mount", "diagnose", "policy",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunToken<'a> {
    Workspace(&'a str),
    ExtraMount(&'a str),
    Other(&'a str),
    AgentArgs(&'a [&'a str]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseProblem {
    MissingValue,
    MissingHost,
    MissingGuest,
    DuplicateOrAmbiguous,
    UnknownOption,
    UnsupportedShape,
}

/// 只识别工作区、额外挂载和参数分界符。调用方传入 run 之后的参数。
/// 不尝试解析代理名称、模板和资源限制，也不代用户选择默认目录。
pub fn scan_run<'a>(argv: &'a [&'a str]) -> Result<Vec<RunToken<'a>>, ParseProblem> {
    let mut parts = Vec::new();
    let mut i = 0;
    while let Some(&word) = argv.get(i) {
        i += 1;
        match word {
            "--" => {
                parts.push(RunToken::AgentArgs(&argv[i..]));
                break;
            }
            "-w" | "--workspace" | "--mount" => {
                let value = *argv.get(i).ok_or(ParseProblem::MissingValue)?;
                i += 1;
                if word == "--mount" {
                    parts.push(RunToken::ExtraMount(value));
                } else {
                    parts.push(RunToken::Workspace(value));
                }
            }
            _ => parts.push(RunToken::Other(word)),
        }
    }
    Ok(parts)
}

/// 文本投影，故意不含任何可执行命令、句柄或 RPC 接口。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MountSpec<'a> {
    pub host: &'a str,
    pub guest: &'a str,
    pub read_only: bool,
}

/// 对应有名称的参数形式。仅覆盖可无歧义解释的常见输入。
/// 重复值的原始优先级不能仅凭字符串确认，本模型保守地报告歧义。
pub fn named_spec(input: &str) -> Result<MountSpec<'_>, ParseProblem> {
    let (mut host, mut guest, mut ro) = (None, None, None);
    for field in input.split(',') {
        match field.split_once('=') {
            Some((key, val)) => match key {
                "src" | "source" if host.is_none() => host = Some(val),
                "dst" | "target" | "destination" if guest.is_none() => guest = Some(val),
                "type" if val == "bind" => {}
                "src" | "source" | "dst" | "target" | "destination" => {
                    return Err(ParseProblem::DuplicateOrAmbiguous);
                }
                _ => return Err(ParseProblem::UnknownOption),
            },
            None if matches!(field, "ro" | "readonly") && ro.is_none() => ro = Some(true),
            None if matches!(field, "ro" | "readonly") => {
                return Err(ParseProblem::DuplicateOrAmbiguous)
            }
            None => return Err(ParseProblem::UnknownOption),
        }
    }
    let host = host
        .filter(|s| !s.is_empty())
        .ok_or(ParseProblem::MissingHost)?;
    let guest = guest
        .filter(|s| !s.is_empty())
        .ok_or(ParseProblem::MissingGuest)?;
    Ok(MountSpec {
        host,
        guest,
        read_only: ro.unwrap_or(false),
    })
}

/// 短格式的明确子集。主机盘符中的冒号不能当作两端分隔符。
/// 特殊 shell 改写、波浪号展开和原始错误消息不在此函数中。
pub fn short_spec(input: &str) -> Result<MountSpec<'_>, ParseProblem> {
    if input.contains(';') {
        return Err(ParseProblem::UnsupportedShape);
    }
    let (body, read_only) = match input.rsplit_once(':') {
        Some((before, suffix)) if suffix.eq_ignore_ascii_case("ro") => (before, true),
        Some((before, suffix)) if suffix.eq_ignore_ascii_case("rw") => (before, false),
        _ => (input, false),
    };
    let (host, guest) = body.rsplit_once(':').ok_or(ParseProblem::MissingGuest)?;
    if host.is_empty() {
        return Err(ParseProblem::MissingHost);
    }
    if guest.is_empty() {
        return Err(ParseProblem::MissingGuest);
    }
    if !guest.starts_with('/') || (host.len() == 1 && host.as_bytes()[0].is_ascii_alphabetic()) {
        return Err(ParseProblem::UnsupportedShape);
    }
    Ok(MountSpec {
        host,
        guest,
        read_only,
    })
}
