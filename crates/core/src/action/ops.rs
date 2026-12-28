/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/action/ops.rs                                   */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Operation vocabularies: service-manager unit operations and     */
/*            Docker container operations.                                    */
/*                                                                            */
/* ************************************************************************** */

//! Operation vocabularies: service-manager unit operations and Docker container operations.

/// Service-manager operation on a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitOp {
    Start,
    Stop,
    Restart,
    Enable,
    Disable,
    /// Start now and at every boot (one-click "on").
    EnableNow,
    /// Stop now and never start at boot (one-click "off").
    DisableNow,
    /// Forget a failed state (e.g. "start request repeated too quickly") and try again.
    ResetFailed,
}

impl UnitOp {
    pub const ALL: [UnitOp; 8] = [
        UnitOp::Start,
        UnitOp::Stop,
        UnitOp::Restart,
        UnitOp::Enable,
        UnitOp::Disable,
        UnitOp::EnableNow,
        UnitOp::DisableNow,
        UnitOp::ResetFailed,
    ];

    /// Keyword used on the helper command line.
    pub fn keyword(self) -> &'static str {
        match self {
            UnitOp::Start => "start",
            UnitOp::Stop => "stop",
            UnitOp::Restart => "restart",
            UnitOp::Enable => "enable",
            UnitOp::Disable => "disable",
            UnitOp::EnableNow => "enable-now",
            UnitOp::DisableNow => "disable-now",
            UnitOp::ResetFailed => "reset-failed",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|o| o.keyword() == s)
    }

    /// Turkish verb for confirmations and toasts.
    pub fn label(self) -> &'static str {
        match self {
            UnitOp::Start => "Başlat",
            UnitOp::Stop => "Durdur",
            UnitOp::Restart => "Yeniden başlat",
            UnitOp::Enable => "Açılışta başlat",
            UnitOp::Disable => "Açılışta başlatma",
            UnitOp::EnableNow => "Aç (şimdi ve açılışta)",
            UnitOp::DisableNow => "Kapat (şimdi ve açılışta)",
            UnitOp::ResetFailed => "Hatayı temizle",
        }
    }

    /// Operations that may break something and need confirmation.
    pub fn is_disruptive(self) -> bool {
        matches!(self, UnitOp::Stop | UnitOp::Disable | UnitOp::Restart | UnitOp::DisableNow)
    }

    /// `systemctl` arguments before the unit name.
    pub fn systemctl_args(self) -> &'static [&'static str] {
        match self {
            UnitOp::Start => &["start"],
            UnitOp::Stop => &["stop"],
            UnitOp::Restart => &["restart"],
            UnitOp::Enable => &["enable"],
            UnitOp::Disable => &["disable"],
            UnitOp::EnableNow => &["enable", "--now"],
            UnitOp::DisableNow => &["disable", "--now"],
            UnitOp::ResetFailed => &["reset-failed"],
        }
    }
}

/// Docker container operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContainerOp {
    Start,
    Stop,
    Restart,
    Pause,
    Unpause,
    Remove,
}

impl ContainerOp {
    pub fn keyword(self) -> &'static str {
        match self {
            ContainerOp::Start => "start",
            ContainerOp::Stop => "stop",
            ContainerOp::Restart => "restart",
            ContainerOp::Pause => "pause",
            ContainerOp::Unpause => "unpause",
            ContainerOp::Remove => "rm",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ContainerOp::Start => "Başlat",
            ContainerOp::Stop => "Durdur",
            ContainerOp::Restart => "Yeniden başlat",
            ContainerOp::Pause => "Duraklat",
            ContainerOp::Unpause => "Devam ettir",
            ContainerOp::Remove => "Sil",
        }
    }
}
