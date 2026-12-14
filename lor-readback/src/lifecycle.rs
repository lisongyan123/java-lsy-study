//! 供阅读的跨组件调用顺序索引。这里只描述观察到的事件和检查职责。
//! 不执行启动，不发出 RPC，不发出共享请求。Rust 异步状态机的全部分支未复原。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Component {
    Cli,
    Supervisor,
    HcsBackend,
    Guest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence {
    /// 指令、数据或调用关系可直接支撑。
    Static,
    /// 由相邻调用、诊断字符串和协议组合推断。
    Inferred,
    /// 目前只有接口或预期，未确认实际行为。
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    ChooseWorkspace,
    ResolveDirectory,
    InspectWorkspaceSource,
    InspectExtraMounts,
    ReopenRecordUnderLock,
    StoreMetadata,
    ReadExistingMetadata,
    ReviewLaunch,
    PrepareSupervisorInput,
    ParseSupervisorInput,
    InspectStoredWorkspace,
    CountExtraMounts,
    MeasureExtraMounts,
    InspectEachHostAndGuest,
    InspectDirectoryAndVolume,
    PreparePlan9Shares,
    MeasureKernelCommandLine,
    CreateVm,
    StartVm,
    SessionMount,
    FindRecordByName,
    VerifyOnlineAuthorization,
    ModifyPlan9Shares,
    NotifyGuest,
    ConfirmGuestVisibility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation(pub Component, pub Step, pub Evidence);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// 只指新建时带额外挂载、进入开机的场景。
    CreateWithMounts,
    /// 沿用已有记录，确实需要开机。
    Restart,
    /// 已运行时添加一项。
    AddWhileRunning,
}

use Component::*;
use Evidence::*;
use Observation as At;
use Step::*;

const NEW: &[Observation] = &[
    At(Cli, ChooseWorkspace, Static),
    At(Cli, ResolveDirectory, Static),
    At(Cli, InspectWorkspaceSource, Static),
    At(Cli, InspectExtraMounts, Static),
    At(Cli, StoreMetadata, Inferred),
];

const OLD: &[Observation] = &[At(Cli, ReadExistingMetadata, Static)];

const BOOT: &[Observation] = &[
    At(Cli, ReviewLaunch, Static),
    At(Cli, PrepareSupervisorInput, Static),
    At(Supervisor, ParseSupervisorInput, Static),
    At(Supervisor, InspectStoredWorkspace, Static),
    At(Supervisor, CountExtraMounts, Static),
    At(Supervisor, MeasureExtraMounts, Static),
    At(Supervisor, InspectEachHostAndGuest, Static),
    At(HcsBackend, InspectDirectoryAndVolume, Static),
    At(HcsBackend, PreparePlan9Shares, Static),
    At(HcsBackend, MeasureKernelCommandLine, Static),
    At(HcsBackend, CreateVm, Static),
    At(HcsBackend, StartVm, Static),
    At(Guest, ConfirmGuestVisibility, Unresolved),
];

const ONLINE: &[Observation] = &[
    At(Cli, ReadExistingMetadata, Static),
    At(Cli, InspectExtraMounts, Static),
    At(Cli, ReopenRecordUnderLock, Static),
    At(Cli, InspectExtraMounts, Static),
    At(Cli, StoreMetadata, Static),
    At(Cli, SessionMount, Static),
    At(Supervisor, FindRecordByName, Static),
    // 这里标出审计问题，不假设此分支存在，也不把未知当成放行。
    At(Supervisor, VerifyOnlineAuthorization, Unresolved),
    At(HcsBackend, ModifyPlan9Shares, Static),
    At(Supervisor, NotifyGuest, Inferred),
    At(Guest, ConfirmGuestVisibility, Unresolved),
];

/// 每个场景是一份静态阅读提纲。前置阶段以职责分组，不保证每次执行的精确先后。
pub fn outline(route: Route) -> Vec<Observation> {
    match route {
        Route::CreateWithMounts => [NEW, BOOT].concat(),
        Route::Restart => [OLD, BOOT].concat(),
        Route::AddWhileRunning => ONLINE.to_vec(),
    }
}
