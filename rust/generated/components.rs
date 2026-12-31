//! Os componentes dos forms com as propriedades tipadas e a struct de cada form, com os
//! componentes resolvidos ao abrir (`self.edtNome.set_text(ui, ...)`).
//! Gerado pela IDE do Aylis a cada "Gerar código": não edite.

#![allow(non_snake_case, dead_code, unused_imports, clippy::too_many_arguments)]

use aylis::prelude::handles::{self, Handle};
use aylis::prelude::{ComponentId, PropValue, Ui};

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ActivityIndicatorStyle {
    #[default]
    Default,
    Audio,
    Bars,
    Dots,
    Grid,
    Hourglass,
    Ios,
    Orbit,
    Puff,
    Tail,
}

impl aylis::prelude::PropEnum for ActivityIndicatorStyle {
    const NAMES: &'static [&'static str] = &["", "audio", "bars", "dots", "grid", "hourglass", "ios", "orbit", "puff", "tail"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Audio, Self::Bars, Self::Dots, Self::Grid, Self::Hourglass, Self::Ios, Self::Orbit, Self::Puff, Self::Tail].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BreadcrumbStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for BreadcrumbStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonStyle {
    #[default]
    Default,
    Accent,
    Danger,
    Elevated,
    Fab,
    FabExtended,
    Flat,
    Ghost,
    Glass,
    GlassProminent,
    Glossy,
    Icon,
    IconFilled,
    IconOutlined,
    IconTonal,
    Info,
    Link,
    Negative,
    Outline,
    Pill,
    Positive,
    Push,
    Reveal,
    Round,
    Rounded,
    Secondary,
    Success,
    Text,
    Tonal,
    Unelevated,
    Warning,
    CfBtn,
    CfDanger,
    Ex,
    ExCc,
    ExCcOn,
    ExPrimary,
    ExSm,
    ExZoom,
    Pl,
    PlCheck,
    PlClock,
    PlClose,
    PlDim,
    PlItem,
    PlItemOn,
    PlSideX,
    PlSpeed,
    PlTmute,
    PlTmuteOff,
    PlTrick,
    PlVicon,
    PlViconOn,
    S,
    SBack,
    SDanger,
    SOn,
    SPrimary,
    SSeg,
    SSegOn,
    SX,
    Tool,
}

impl aylis::prelude::PropEnum for ButtonStyle {
    const NAMES: &'static [&'static str] = &["", "accent", "danger", "elevated", "fab", "fab_extended", "flat", "ghost", "glass", "glass_prominent", "glossy", "icon", "icon_filled", "icon_outlined", "icon_tonal", "info", "link", "negative", "outline", "pill", "positive", "push", "reveal", "round", "rounded", "secondary", "success", "text", "tonal", "unelevated", "warning", "cf_btn", "cf_danger", "ex", "ex_cc", "ex_cc_on", "ex_primary", "ex_sm", "ex_zoom", "pl", "pl_check", "pl_clock", "pl_close", "pl_dim", "pl_item", "pl_item_on", "pl_side_x", "pl_speed", "pl_tmute", "pl_tmute_off", "pl_trick", "pl_vicon", "pl_vicon_on", "s", "s_back", "s_danger", "s_on", "s_primary", "s_seg", "s_seg_on", "s_x", "tool"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Accent, Self::Danger, Self::Elevated, Self::Fab, Self::FabExtended, Self::Flat, Self::Ghost, Self::Glass, Self::GlassProminent, Self::Glossy, Self::Icon, Self::IconFilled, Self::IconOutlined, Self::IconTonal, Self::Info, Self::Link, Self::Negative, Self::Outline, Self::Pill, Self::Positive, Self::Push, Self::Reveal, Self::Round, Self::Rounded, Self::Secondary, Self::Success, Self::Text, Self::Tonal, Self::Unelevated, Self::Warning, Self::CfBtn, Self::CfDanger, Self::Ex, Self::ExCc, Self::ExCcOn, Self::ExPrimary, Self::ExSm, Self::ExZoom, Self::Pl, Self::PlCheck, Self::PlClock, Self::PlClose, Self::PlDim, Self::PlItem, Self::PlItemOn, Self::PlSideX, Self::PlSpeed, Self::PlTmute, Self::PlTmuteOff, Self::PlTrick, Self::PlVicon, Self::PlViconOn, Self::S, Self::SBack, Self::SDanger, Self::SOn, Self::SPrimary, Self::SSeg, Self::SSegOn, Self::SX, Self::Tool].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckBoxStyle {
    #[default]
    Default,
    Round,
    Mod,
    Web,
}

impl aylis::prelude::PropEnum for CheckBoxStyle {
    const NAMES: &'static [&'static str] = &["", "round", "mod", "web"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Round, Self::Mod, Self::Web].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChipStyle {
    #[default]
    Default,
    Danger,
    Filter,
    Input,
    Outline,
    Success,
    Warning,
}

impl aylis::prelude::PropEnum for ChipStyle {
    const NAMES: &'static [&'static str] = &["", "danger", "filter", "input", "outline", "success", "warning"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Danger, Self::Filter, Self::Input, Self::Outline, Self::Success, Self::Warning].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CircleStyle {
    #[default]
    Default,
    SDot,
}

impl aylis::prelude::PropEnum for CircleStyle {
    const NAMES: &'static [&'static str] = &["", "s_dot"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::SDot].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ComboBoxStyle {
    #[default]
    Default,
    Outlined,
    Ex,
}

impl aylis::prelude::PropEnum for ComboBoxStyle {
    const NAMES: &'static [&'static str] = &["", "outlined", "ex"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Outlined, Self::Ex].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CropBoxStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for CropBoxStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EditStyle {
    #[default]
    Default,
    Filled,
    Flat,
    Outlined,
    Search,
    Ex,
    PlSearch,
    PlSpkEdit,
}

impl aylis::prelude::PropEnum for EditStyle {
    const NAMES: &'static [&'static str] = &["", "filled", "flat", "outlined", "search", "ex", "pl_search", "pl_spk_edit"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Filled, Self::Flat, Self::Outlined, Self::Search, Self::Ex, Self::PlSearch, Self::PlSpkEdit].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EllipseStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for EllipseStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FirewallStatusBlock {
    #[default]
    None,
    Unknown,
    Rule,
    NotAllowed,
    AllInbound,
}

impl aylis::prelude::PropEnum for FirewallStatusBlock {
    const NAMES: &'static [&'static str] = &["none", "unknown", "rule", "not_allowed", "all_inbound"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::None, Self::Unknown, Self::Rule, Self::NotAllowed, Self::AllInbound].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlowLayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FlowLayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormName {
    #[default]
    Default,
    FrmMain,
    FrmSettings,
    FrmPlayer,
    FrmViewer,
    FrmExport,
    FrmPicker,
    FraGeneral,
    FraOnRecord,
    FraFiles,
    FraVideo,
    FraAudio,
    FraReplay,
    FraHotkeys,
    FraDevices,
    FraTranscribe,
    FraUpdates,
    FraAbout,
    FraWindowCard,
    FraAreaButton,
    FraSourceRow,
    FraLegendRow,
    FraLibGroup,
    FraRecCard,
    FraFolderCard,
    FraInfoSection,
    FraInfoRow,
    FraViewOption,
    FraTrackCard,
    FraTurn,
    FraSpeakerEdit,
    FraHiddenFolder,
    FraDeviceGroup,
    FraDeviceRow,
    FraQueueRow,
    FraAboutItem,
    FraHotkeyCard,
    FraVtLevel,
    FraSliderTick,
    FraExPill,
    FraExTick,
    FraExPartLabel,
    FraConfirm,
    FrmPrint,
    FrmPin,
    FrmRecIndicator,
    FrmAreaFrame,
    FrmAreaButton,
    FrmAreaSelect,
}

impl aylis::prelude::PropEnum for FormName {
    const NAMES: &'static [&'static str] = &["", "frmMain", "frmSettings", "frmPlayer", "frmViewer", "frmExport", "frmPicker", "fraGeneral", "fraOnRecord", "fraFiles", "fraVideo", "fraAudio", "fraReplay", "fraHotkeys", "fraDevices", "fraTranscribe", "fraUpdates", "fraAbout", "fraWindowCard", "fraAreaButton", "fraSourceRow", "fraLegendRow", "fraLibGroup", "fraRecCard", "fraFolderCard", "fraInfoSection", "fraInfoRow", "fraViewOption", "fraTrackCard", "fraTurn", "fraSpeakerEdit", "fraHiddenFolder", "fraDeviceGroup", "fraDeviceRow", "fraQueueRow", "fraAboutItem", "fraHotkeyCard", "fraVtLevel", "fraSliderTick", "fraExPill", "fraExTick", "fraExPartLabel", "fraConfirm", "frmPrint", "frmPin", "frmRecIndicator", "frmAreaFrame", "frmAreaButton", "frmAreaSelect"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::FrmMain, Self::FrmSettings, Self::FrmPlayer, Self::FrmViewer, Self::FrmExport, Self::FrmPicker, Self::FraGeneral, Self::FraOnRecord, Self::FraFiles, Self::FraVideo, Self::FraAudio, Self::FraReplay, Self::FraHotkeys, Self::FraDevices, Self::FraTranscribe, Self::FraUpdates, Self::FraAbout, Self::FraWindowCard, Self::FraAreaButton, Self::FraSourceRow, Self::FraLegendRow, Self::FraLibGroup, Self::FraRecCard, Self::FraFolderCard, Self::FraInfoSection, Self::FraInfoRow, Self::FraViewOption, Self::FraTrackCard, Self::FraTurn, Self::FraSpeakerEdit, Self::FraHiddenFolder, Self::FraDeviceGroup, Self::FraDeviceRow, Self::FraQueueRow, Self::FraAboutItem, Self::FraHotkeyCard, Self::FraVtLevel, Self::FraSliderTick, Self::FraExPill, Self::FraExTick, Self::FraExPartLabel, Self::FraConfirm, Self::FrmPrint, Self::FrmPin, Self::FrmRecIndicator, Self::FrmAreaFrame, Self::FrmAreaButton, Self::FrmAreaSelect].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FormStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FormStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FrameStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FrameStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FrameViewStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for FrameViewStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconStyle {
    #[default]
    Default,
    Muted,
}

impl aylis::prelude::PropEnum for IconStyle {
    const NAMES: &'static [&'static str] = &["", "muted"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Muted].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for ImageStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LabelStyle {
    #[default]
    Default,
    Caption,
    Error,
    Heading,
    Kbd,
    Link,
    Mono,
    Muted,
    Title,
    Action,
    Body,
    CfMsg,
    CfTitle,
    Count,
    ExBadge,
    ExChk,
    ExCol,
    ExHint,
    ExLabel,
    ExTick,
    ExTitle,
    ExVal,
    ExVal2,
    ExX,
    H2,
    Key,
    Legend,
    LegendTrack,
    Meta,
    PlBadge,
    PlCaption,
    PlClock,
    PlEmpty,
    PlIkey,
    PlIval,
    PlKey,
    PlKeyOn,
    PlLoading,
    PlOpt,
    PlOptOn,
    PlPct,
    PlSect,
    PlSideTitle,
    PlSpk,
    PlTime,
    PlTitle,
    PlTrack,
    PlTtext,
    PlTtime,
    PlVlabel,
    PlVol,
    PlZoom,
    Row,
    SAboutL,
    SAboutV,
    SBig,
    SDesc,
    SDetail,
    SEnd,
    SErr,
    SGroup,
    SHint,
    SInfo,
    SInline,
    SInline3,
    SKnob,
    SLabel,
    SLink,
    SList,
    SName,
    SName2,
    SOk,
    SPill,
    SPlus,
    SQ,
    SQDot,
    SQDur,
    SQNow,
    SQNow12,
    SQOn,
    SStatus,
    SStatusFail,
    SStatusOk,
    STab,
    STabOn,
    STag,
    STagText,
    STick,
    STitle,
    SWarn,
    Section,
    Size,
    Status,
    Sub,
    Timer,
    TimerMs,
    Val,
}

impl aylis::prelude::PropEnum for LabelStyle {
    const NAMES: &'static [&'static str] = &["", "caption", "error", "heading", "kbd", "link", "mono", "muted", "title", "action", "body", "cf_msg", "cf_title", "count", "ex_badge", "ex_chk", "ex_col", "ex_hint", "ex_label", "ex_tick", "ex_title", "ex_val", "ex_val2", "ex_x", "h2", "key", "legend", "legend_track", "meta", "pl_badge", "pl_caption", "pl_clock", "pl_empty", "pl_ikey", "pl_ival", "pl_key", "pl_key_on", "pl_loading", "pl_opt", "pl_opt_on", "pl_pct", "pl_sect", "pl_side_title", "pl_spk", "pl_time", "pl_title", "pl_track", "pl_ttext", "pl_ttime", "pl_vlabel", "pl_vol", "pl_zoom", "row", "s_about_l", "s_about_v", "s_big", "s_desc", "s_detail", "s_end", "s_err", "s_group", "s_hint", "s_info", "s_inline", "s_inline3", "s_knob", "s_label", "s_link", "s_list", "s_name", "s_name2", "s_ok", "s_pill", "s_plus", "s_q", "s_q_dot", "s_q_dur", "s_q_now", "s_q_now12", "s_q_on", "s_status", "s_status_fail", "s_status_ok", "s_tab", "s_tab_on", "s_tag", "s_tag_text", "s_tick", "s_title", "s_warn", "section", "size", "status", "sub", "timer", "timer_ms", "val"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Caption, Self::Error, Self::Heading, Self::Kbd, Self::Link, Self::Mono, Self::Muted, Self::Title, Self::Action, Self::Body, Self::CfMsg, Self::CfTitle, Self::Count, Self::ExBadge, Self::ExChk, Self::ExCol, Self::ExHint, Self::ExLabel, Self::ExTick, Self::ExTitle, Self::ExVal, Self::ExVal2, Self::ExX, Self::H2, Self::Key, Self::Legend, Self::LegendTrack, Self::Meta, Self::PlBadge, Self::PlCaption, Self::PlClock, Self::PlEmpty, Self::PlIkey, Self::PlIval, Self::PlKey, Self::PlKeyOn, Self::PlLoading, Self::PlOpt, Self::PlOptOn, Self::PlPct, Self::PlSect, Self::PlSideTitle, Self::PlSpk, Self::PlTime, Self::PlTitle, Self::PlTrack, Self::PlTtext, Self::PlTtime, Self::PlVlabel, Self::PlVol, Self::PlZoom, Self::Row, Self::SAboutL, Self::SAboutV, Self::SBig, Self::SDesc, Self::SDetail, Self::SEnd, Self::SErr, Self::SGroup, Self::SHint, Self::SInfo, Self::SInline, Self::SInline3, Self::SKnob, Self::SLabel, Self::SLink, Self::SList, Self::SName, Self::SName2, Self::SOk, Self::SPill, Self::SPlus, Self::SQ, Self::SQDot, Self::SQDur, Self::SQNow, Self::SQNow12, Self::SQOn, Self::SStatus, Self::SStatusFail, Self::SStatusOk, Self::STab, Self::STabOn, Self::STag, Self::STagText, Self::STick, Self::STitle, Self::SWarn, Self::Section, Self::Size, Self::Status, Self::Sub, Self::Timer, Self::TimerMs, Self::Val].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for LayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LevelMeterStyle {
    #[default]
    Default,
    Stereo,
    Vertical,
}

impl aylis::prelude::PropEnum for LevelMeterStyle {
    const NAMES: &'static [&'static str] = &["", "stereo", "vertical"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Stereo, Self::Vertical].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MediaCardStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for MediaCardStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MemoStyle {
    #[default]
    Default,
    Flat,
}

impl aylis::prelude::PropEnum for MemoStyle {
    const NAMES: &'static [&'static str] = &["", "flat"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Flat].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PanelStyle {
    #[default]
    Default,
    Appbar,
    Card,
    Filled,
    Flat,
    Glass,
    Outlined,
    Overlay,
    Reveal,
    Sidebar,
    Box,
    CfCard,
    Column,
    Dialog,
    ExChk,
    ExChkOn,
    ExHead,
    ExStage,
    ExTl,
    Pane,
    PlBadge,
    PlBox,
    PlBoxOn,
    PlCard,
    PlFlash,
    PlHead,
    PlLoading,
    PlOpt,
    PlPop,
    PlRadio,
    PlRadioOn,
    PlTurn,
    PlTurnOn,
    PlView,
    PlViewOn,
    Player,
    Plside,
    Row,
    RowActive,
    SBar,
    SBarFill,
    SBarOn,
    SBox,
    SDev,
    SFrame,
    SMod,
    SModOn,
    SPill,
    SQCur,
    SQRow,
    SSegBox,
    SSide,
    SStage,
    STab,
    STabOn,
    STag,
    SVt,
    SVtA,
    SVtB,
    Scrim,
    Wcard,
}

impl aylis::prelude::PropEnum for PanelStyle {
    const NAMES: &'static [&'static str] = &["", "appbar", "card", "filled", "flat", "glass", "outlined", "overlay", "reveal", "sidebar", "box", "cf_card", "column", "dialog", "ex_chk", "ex_chk_on", "ex_head", "ex_stage", "ex_tl", "pane", "pl_badge", "pl_box", "pl_box_on", "pl_card", "pl_flash", "pl_head", "pl_loading", "pl_opt", "pl_pop", "pl_radio", "pl_radio_on", "pl_turn", "pl_turn_on", "pl_view", "pl_view_on", "player", "plside", "row", "row_active", "s_bar", "s_bar_fill", "s_bar_on", "s_box", "s_dev", "s_frame", "s_mod", "s_mod_on", "s_pill", "s_q_cur", "s_q_row", "s_seg_box", "s_side", "s_stage", "s_tab", "s_tab_on", "s_tag", "s_vt", "s_vt_a", "s_vt_b", "scrim", "wcard"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Appbar, Self::Card, Self::Filled, Self::Flat, Self::Glass, Self::Outlined, Self::Overlay, Self::Reveal, Self::Sidebar, Self::Box, Self::CfCard, Self::Column, Self::Dialog, Self::ExChk, Self::ExChkOn, Self::ExHead, Self::ExStage, Self::ExTl, Self::Pane, Self::PlBadge, Self::PlBox, Self::PlBoxOn, Self::PlCard, Self::PlFlash, Self::PlHead, Self::PlLoading, Self::PlOpt, Self::PlPop, Self::PlRadio, Self::PlRadioOn, Self::PlTurn, Self::PlTurnOn, Self::PlView, Self::PlViewOn, Self::Player, Self::Plside, Self::Row, Self::RowActive, Self::SBar, Self::SBarFill, Self::SBarOn, Self::SBox, Self::SDev, Self::SFrame, Self::SMod, Self::SModOn, Self::SPill, Self::SQCur, Self::SQRow, Self::SSegBox, Self::SSide, Self::SStage, Self::STab, Self::STabOn, Self::STag, Self::SVt, Self::SVtA, Self::SVtB, Self::Scrim, Self::Wcard].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PathStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for PathStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressBarStyle {
    #[default]
    Default,
    Danger,
    Success,
    Thin,
    Ex,
}

impl aylis::prelude::PropEnum for ProgressBarStyle {
    const NAMES: &'static [&'static str] = &["", "danger", "success", "thin", "ex"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Danger, Self::Success, Self::Thin, Self::Ex].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RecordButtonStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for RecordButtonStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RectangleStyle {
    #[default]
    Default,
    Edge,
    Edge2,
    ExRuler,
    ExSb,
    ExTick,
    PlLine,
    PlLine2,
    PlTurnMark,
    Sep,
    Stripe,
}

impl aylis::prelude::PropEnum for RectangleStyle {
    const NAMES: &'static [&'static str] = &["", "edge", "edge2", "ex_ruler", "ex_sb", "ex_tick", "pl_line", "pl_line2", "pl_turn_mark", "sep", "stripe"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Edge, Self::Edge2, Self::ExRuler, Self::ExSb, Self::ExTick, Self::PlLine, Self::PlLine2, Self::PlTurnMark, Self::Sep, Self::Stripe].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScreenLayoutStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for ScreenLayoutStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollBoxStyle {
    #[default]
    Default,
    Horizontal,
    Refresh,
}

impl aylis::prelude::PropEnum for ScrollBoxStyle {
    const NAMES: &'static [&'static str] = &["", "horizontal", "refresh"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Horizontal, Self::Refresh].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SegmentedControlStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for SegmentedControlStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitterStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for SplitterStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwitchStyle {
    #[default]
    Default,
    Success,
}

impl aylis::prelude::PropEnum for SwitchStyle {
    const NAMES: &'static [&'static str] = &["", "success"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Success].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabControlStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TabControlStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabItemStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TabItemStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ThemeName {
    #[default]
    Default,
    AylisLight,
    AylisDark,
    Material3Light,
    Material3Dark,
    Material2Light,
    Material2Dark,
    Android7Light,
    Android7Dark,
    IOS26Light,
    IOS26Dark,
    IOS13Light,
    IOS13Dark,
    IOS7Light,
    WinUI3Light,
    WinUI3Dark,
    Windows11Light,
    Windows11Dark,
    Windows10Light,
    Windows10Dark,
    Win32,
    Windows7,
    WindowsPhoneDark,
    WindowsPhoneLight,
    Vuetify3Light,
    Vuetify3Dark,
    Bootstrap5Light,
    Bootstrap5Dark,
    ShadcnUiLight,
    ShadcnUiDark,
    AntDesign5Light,
    AntDesign5Dark,
    ChakraUILight,
    ChakraUIDark,
    Quasar2Light,
    Quasar2Dark,
    NoOBSDark,
    NoOBSLight,
}

impl aylis::prelude::PropEnum for ThemeName {
    const NAMES: &'static [&'static str] = &["", "Aylis Light", "Aylis Dark", "Material 3 Light", "Material 3 Dark", "Material 2 Light", "Material 2 Dark", "Android 7 Light", "Android 7 Dark", "iOS 26 Light", "iOS 26 Dark", "iOS 13 Light", "iOS 13 Dark", "iOS 7 Light", "WinUI 3 Light", "WinUI 3 Dark", "Windows 11 Light", "Windows 11 Dark", "Windows 10 Light", "Windows 10 Dark", "Win32", "Windows 7", "Windows Phone Dark", "Windows Phone Light", "Vuetify 3 Light", "Vuetify 3 Dark", "Bootstrap 5 Light", "Bootstrap 5 Dark", "shadcn/ui Light", "shadcn/ui Dark", "Ant Design 5 Light", "Ant Design 5 Dark", "Chakra UI Light", "Chakra UI Dark", "Quasar 2 Light", "Quasar 2 Dark", "NoOBS Dark", "NoOBS Light"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::AylisLight, Self::AylisDark, Self::Material3Light, Self::Material3Dark, Self::Material2Light, Self::Material2Dark, Self::Android7Light, Self::Android7Dark, Self::IOS26Light, Self::IOS26Dark, Self::IOS13Light, Self::IOS13Dark, Self::IOS7Light, Self::WinUI3Light, Self::WinUI3Dark, Self::Windows11Light, Self::Windows11Dark, Self::Windows10Light, Self::Windows10Dark, Self::Win32, Self::Windows7, Self::WindowsPhoneDark, Self::WindowsPhoneLight, Self::Vuetify3Light, Self::Vuetify3Dark, Self::Bootstrap5Light, Self::Bootstrap5Dark, Self::ShadcnUiLight, Self::ShadcnUiDark, Self::AntDesign5Light, Self::AntDesign5Dark, Self::ChakraUILight, Self::ChakraUIDark, Self::Quasar2Light, Self::Quasar2Dark, Self::NoOBSDark, Self::NoOBSLight].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TitleBarStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for TitleBarStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastStackStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for ToastStackStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TrackBarStyle {
    #[default]
    Default,
    Ex,
    PlTrack,
    PlVol,
}

impl aylis::prelude::PropEnum for TrackBarStyle {
    const NAMES: &'static [&'static str] = &["", "ex", "pl_track", "pl_vol"];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default, Self::Ex, Self::PlTrack, Self::PlVol].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Os valores de um enum do acesso tipado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WaveformStyle {
    #[default]
    Default,
}

impl aylis::prelude::PropEnum for WaveformStyle {
    const NAMES: &'static [&'static str] = &[""];
    fn from_index(index: usize) -> Option<Self> {
        [Self::Default].get(index).copied()
    }
    fn index(self) -> usize {
        self as usize
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct CursorPosition {
    pub x: i64,
    pub y: i64,
    pub monitor: i64,
    pub dp_x: f64,
    pub dp_y: f64,
}

impl CursorPosition {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            x: v.get("x").and_then(|x| x.as_i64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_i64()).unwrap_or_default(),
            monitor: v.get("monitor").and_then(|x| x.as_i64()).unwrap_or_default(),
            dp_x: v.get("dp_x").and_then(|x| x.as_f64()).unwrap_or_default(),
            dp_y: v.get("dp_y").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        m.insert("monitor".into(), aylis::json::serde_json::Value::from(self.monitor));
        m.insert("dp_x".into(), aylis::json::serde_json::Value::from(self.dp_x));
        m.insert("dp_y".into(), aylis::json::serde_json::Value::from(self.dp_y));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for CursorPosition {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct DiskSpace {
    pub available: f64,
    pub free: f64,
    pub total: f64,
}

impl DiskSpace {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            available: v.get("available").and_then(|x| x.as_f64()).unwrap_or_default(),
            free: v.get("free").and_then(|x| x.as_f64()).unwrap_or_default(),
            total: v.get("total").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("available".into(), aylis::json::serde_json::Value::from(self.available));
        m.insert("free".into(), aylis::json::serde_json::Value::from(self.free));
        m.insert("total".into(), aylis::json::serde_json::Value::from(self.total));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for DiskSpace {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct FirewallStatus {
    pub allowed: bool,
    pub block: FirewallStatusBlock,
    pub public_network: bool,
}

impl FirewallStatus {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            allowed: v.get("allowed").and_then(|x| x.as_bool()).unwrap_or_default(),
            block: v.get("block").and_then(|x| x.as_str()).and_then(<FirewallStatusBlock as aylis::prelude::PropEnum>::from_name).or_else(|| <FirewallStatusBlock as aylis::prelude::PropEnum>::from_index(0)).expect("enum"),
            public_network: v.get("public_network").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("allowed".into(), aylis::json::serde_json::Value::from(self.allowed));
        m.insert("block".into(), aylis::json::serde_json::Value::from(aylis::prelude::PropEnum::name(self.block)));
        m.insert("public_network".into(), aylis::json::serde_json::Value::from(self.public_network));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for FirewallStatus {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct GpuInfo {
    pub name: String,
    pub vendor: String,
    pub vendor_id: i64,
    pub device_id: i64,
    pub driver: String,
    pub node: String,
    pub render_node: String,
}

impl GpuInfo {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            vendor: v.get("vendor").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            vendor_id: v.get("vendor_id").and_then(|x| x.as_i64()).unwrap_or_default(),
            device_id: v.get("device_id").and_then(|x| x.as_i64()).unwrap_or_default(),
            driver: v.get("driver").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            node: v.get("node").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            render_node: v.get("render_node").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("vendor".into(), aylis::json::serde_json::Value::from(self.vendor.clone()));
        m.insert("vendor_id".into(), aylis::json::serde_json::Value::from(self.vendor_id));
        m.insert("device_id".into(), aylis::json::serde_json::Value::from(self.device_id));
        m.insert("driver".into(), aylis::json::serde_json::Value::from(self.driver.clone()));
        m.insert("node".into(), aylis::json::serde_json::Value::from(self.node.clone()));
        m.insert("render_node".into(), aylis::json::serde_json::Value::from(self.render_node.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for GpuInfo {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ImagePoint {
    pub x: f64,
    pub y: f64,
}

impl ImagePoint {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            x: v.get("x").and_then(|x| x.as_f64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ImagePoint {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ImageRect {
    pub x: f64,
    pub y: f64,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl ImageRect {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            x: v.get("x").and_then(|x| x.as_f64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_f64()).unwrap_or_default(),
            width: v.get("width").and_then(|x| x.as_f64()),
            height: v.get("height").and_then(|x| x.as_f64()),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        if let Some(x) = self.width {
            m.insert("width".into(), aylis::json::serde_json::Value::from(x));
        }
        if let Some(x) = self.height {
            m.insert("height".into(), aylis::json::serde_json::Value::from(x));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ImageRect {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ImageViewport {
    pub zoom: f64,
    pub x: f64,
    pub y: f64,
}

impl ImageViewport {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            zoom: v.get("zoom").and_then(|x| x.as_f64()).unwrap_or_default(),
            x: v.get("x").and_then(|x| x.as_f64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("zoom".into(), aylis::json::serde_json::Value::from(self.zoom));
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ImageViewport {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct JumpTask {
    pub name: String,
    pub arguments: String,
}

impl JumpTask {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            arguments: v.get("arguments").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("arguments".into(), aylis::json::serde_json::Value::from(self.arguments.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for JumpTask {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct LineColor {
    pub line: i64,
    pub color: Option<aylis::prelude::Color>,
}

impl LineColor {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            line: v.get("line").and_then(|x| x.as_i64()).unwrap_or_default(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("line".into(), aylis::json::serde_json::Value::from(self.line));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for LineColor {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct LockKeys {
    pub caps_lock: bool,
    pub num_lock: bool,
    pub scroll_lock: bool,
}

impl LockKeys {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            caps_lock: v.get("caps_lock").and_then(|x| x.as_bool()).unwrap_or_default(),
            num_lock: v.get("num_lock").and_then(|x| x.as_bool()).unwrap_or_default(),
            scroll_lock: v.get("scroll_lock").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("caps_lock".into(), aylis::json::serde_json::Value::from(self.caps_lock));
        m.insert("num_lock".into(), aylis::json::serde_json::Value::from(self.num_lock));
        m.insert("scroll_lock".into(), aylis::json::serde_json::Value::from(self.scroll_lock));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for LockKeys {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ModifierKeys {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub meta: bool,
}

impl ModifierKeys {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            ctrl: v.get("ctrl").and_then(|x| x.as_bool()).unwrap_or_default(),
            shift: v.get("shift").and_then(|x| x.as_bool()).unwrap_or_default(),
            alt: v.get("alt").and_then(|x| x.as_bool()).unwrap_or_default(),
            meta: v.get("meta").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("ctrl".into(), aylis::json::serde_json::Value::from(self.ctrl));
        m.insert("shift".into(), aylis::json::serde_json::Value::from(self.shift));
        m.insert("alt".into(), aylis::json::serde_json::Value::from(self.alt));
        m.insert("meta".into(), aylis::json::serde_json::Value::from(self.meta));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ModifierKeys {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct VideoMode {
    pub width: i64,
    pub height: i64,
    pub bit_depth: i64,
    pub refresh_hz: f64,
}

impl VideoMode {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            width: v.get("width").and_then(|x| x.as_i64()).unwrap_or_default(),
            height: v.get("height").and_then(|x| x.as_i64()).unwrap_or_default(),
            bit_depth: v.get("bit_depth").and_then(|x| x.as_i64()).unwrap_or_default(),
            refresh_hz: v.get("refresh_hz").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("width".into(), aylis::json::serde_json::Value::from(self.width));
        m.insert("height".into(), aylis::json::serde_json::Value::from(self.height));
        m.insert("bit_depth".into(), aylis::json::serde_json::Value::from(self.bit_depth));
        m.insert("refresh_hz".into(), aylis::json::serde_json::Value::from(self.refresh_hz));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for VideoMode {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub index: i64,
    pub name: String,
    pub device: String,
    pub device_path: String,
    pub primary: bool,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
    pub work_x: i64,
    pub work_y: i64,
    pub work_width: i64,
    pub work_height: i64,
    pub scale: f64,
    pub refresh_hz: f64,
    pub modes: Vec<VideoMode>,
}

impl Monitor {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            index: v.get("index").and_then(|x| x.as_i64()).unwrap_or_default(),
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            device: v.get("device").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            device_path: v.get("device_path").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            primary: v.get("primary").and_then(|x| x.as_bool()).unwrap_or_default(),
            x: v.get("x").and_then(|x| x.as_i64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_i64()).unwrap_or_default(),
            width: v.get("width").and_then(|x| x.as_i64()).unwrap_or_default(),
            height: v.get("height").and_then(|x| x.as_i64()).unwrap_or_default(),
            work_x: v.get("work_x").and_then(|x| x.as_i64()).unwrap_or_default(),
            work_y: v.get("work_y").and_then(|x| x.as_i64()).unwrap_or_default(),
            work_width: v.get("work_width").and_then(|x| x.as_i64()).unwrap_or_default(),
            work_height: v.get("work_height").and_then(|x| x.as_i64()).unwrap_or_default(),
            scale: v.get("scale").and_then(|x| x.as_f64()).unwrap_or_default(),
            refresh_hz: v.get("refresh_hz").and_then(|x| x.as_f64()).unwrap_or_default(),
            modes: v.get("modes").and_then(|x| x.as_array()).map(|a| a.iter().map(VideoMode::from_json).collect()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("index".into(), aylis::json::serde_json::Value::from(self.index));
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("device".into(), aylis::json::serde_json::Value::from(self.device.clone()));
        m.insert("device_path".into(), aylis::json::serde_json::Value::from(self.device_path.clone()));
        m.insert("primary".into(), aylis::json::serde_json::Value::from(self.primary));
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        m.insert("width".into(), aylis::json::serde_json::Value::from(self.width));
        m.insert("height".into(), aylis::json::serde_json::Value::from(self.height));
        m.insert("work_x".into(), aylis::json::serde_json::Value::from(self.work_x));
        m.insert("work_y".into(), aylis::json::serde_json::Value::from(self.work_y));
        m.insert("work_width".into(), aylis::json::serde_json::Value::from(self.work_width));
        m.insert("work_height".into(), aylis::json::serde_json::Value::from(self.work_height));
        m.insert("scale".into(), aylis::json::serde_json::Value::from(self.scale));
        m.insert("refresh_hz".into(), aylis::json::serde_json::Value::from(self.refresh_hz));
        m.insert("modes".into(), aylis::json::serde_json::Value::Array(self.modes.iter().map(|r| r.to_json()).collect()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for Monitor {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ResourceUsage {
    pub memory_total: f64,
    pub memory_available: f64,
    pub process_memory: f64,
    pub process_cpu: f64,
    pub cpu_count: i64,
    pub system_cpu: f64,
}

impl ResourceUsage {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            memory_total: v.get("memory_total").and_then(|x| x.as_f64()).unwrap_or_default(),
            memory_available: v.get("memory_available").and_then(|x| x.as_f64()).unwrap_or_default(),
            process_memory: v.get("process_memory").and_then(|x| x.as_f64()).unwrap_or_default(),
            process_cpu: v.get("process_cpu").and_then(|x| x.as_f64()).unwrap_or_default(),
            cpu_count: v.get("cpu_count").and_then(|x| x.as_i64()).unwrap_or_default(),
            system_cpu: v.get("system_cpu").and_then(|x| x.as_f64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("memory_total".into(), aylis::json::serde_json::Value::from(self.memory_total));
        m.insert("memory_available".into(), aylis::json::serde_json::Value::from(self.memory_available));
        m.insert("process_memory".into(), aylis::json::serde_json::Value::from(self.process_memory));
        m.insert("process_cpu".into(), aylis::json::serde_json::Value::from(self.process_cpu));
        m.insert("cpu_count".into(), aylis::json::serde_json::Value::from(self.cpu_count));
        m.insert("system_cpu".into(), aylis::json::serde_json::Value::from(self.system_cpu));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ResourceUsage {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenRecord {
    pub id: String,
    pub name: String,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
    pub enabled: bool,
    pub camera: bool,
}

impl ScreenRecord {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            x: v.get("x").and_then(|x| x.as_i64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_i64()).unwrap_or_default(),
            width: v.get("width").and_then(|x| x.as_i64()).unwrap_or_default(),
            height: v.get("height").and_then(|x| x.as_i64()).unwrap_or_default(),
            enabled: v.get("enabled").and_then(|x| x.as_bool()).unwrap_or_default(),
            camera: v.get("camera").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("id".into(), aylis::json::serde_json::Value::from(self.id.clone()));
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        m.insert("width".into(), aylis::json::serde_json::Value::from(self.width));
        m.insert("height".into(), aylis::json::serde_json::Value::from(self.height));
        m.insert("enabled".into(), aylis::json::serde_json::Value::from(self.enabled));
        m.insert("camera".into(), aylis::json::serde_json::Value::from(self.camera));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ScreenRecord {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub label: String,
    pub detail: String,
    pub insert: String,
    pub kind: String,
}

impl Suggestion {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            label: v.get("label").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            detail: v.get("detail").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            insert: v.get("insert").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            kind: v.get("kind").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("label".into(), aylis::json::serde_json::Value::from(self.label.clone()));
        m.insert("detail".into(), aylis::json::serde_json::Value::from(self.detail.clone()));
        m.insert("insert".into(), aylis::json::serde_json::Value::from(self.insert.clone()));
        m.insert("kind".into(), aylis::json::serde_json::Value::from(self.kind.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for Suggestion {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct SyntaxToken {
    pub name: String,
    pub words: Vec<String>,
    pub prefix: String,
    pub color: Option<aylis::prelude::Color>,
}

impl SyntaxToken {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            words: v.get("words").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default(),
            prefix: v.get("prefix").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("name".into(), aylis::json::serde_json::Value::from(self.name.clone()));
        m.insert("words".into(), aylis::json::serde_json::Value::from(self.words.clone()));
        m.insert("prefix".into(), aylis::json::serde_json::Value::from(self.prefix.clone()));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for SyntaxToken {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct SystemCursorImage {
    pub png: String,
    pub width: i64,
    pub height: i64,
    pub hot_x: i64,
    pub hot_y: i64,
}

impl SystemCursorImage {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            png: v.get("png").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            width: v.get("width").and_then(|x| x.as_i64()).unwrap_or_default(),
            height: v.get("height").and_then(|x| x.as_i64()).unwrap_or_default(),
            hot_x: v.get("hot_x").and_then(|x| x.as_i64()).unwrap_or_default(),
            hot_y: v.get("hot_y").and_then(|x| x.as_i64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("png".into(), aylis::json::serde_json::Value::from(self.png.clone()));
        m.insert("width".into(), aylis::json::serde_json::Value::from(self.width));
        m.insert("height".into(), aylis::json::serde_json::Value::from(self.height));
        m.insert("hot_x".into(), aylis::json::serde_json::Value::from(self.hot_x));
        m.insert("hot_y".into(), aylis::json::serde_json::Value::from(self.hot_y));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for SystemCursorImage {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct SystemWindow {
    pub id: i64,
    pub title: String,
    pub process: String,
    pub process_id: i64,
    pub class: String,
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
    pub client_x: i64,
    pub client_y: i64,
    pub client_width: i64,
    pub client_height: i64,
    pub monitor: i64,
    pub minimized: bool,
}

impl SystemWindow {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            id: v.get("id").and_then(|x| x.as_i64()).unwrap_or_default(),
            title: v.get("title").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            process: v.get("process").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            process_id: v.get("process_id").and_then(|x| x.as_i64()).unwrap_or_default(),
            class: v.get("class").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            x: v.get("x").and_then(|x| x.as_i64()).unwrap_or_default(),
            y: v.get("y").and_then(|x| x.as_i64()).unwrap_or_default(),
            width: v.get("width").and_then(|x| x.as_i64()).unwrap_or_default(),
            height: v.get("height").and_then(|x| x.as_i64()).unwrap_or_default(),
            client_x: v.get("client_x").and_then(|x| x.as_i64()).unwrap_or_default(),
            client_y: v.get("client_y").and_then(|x| x.as_i64()).unwrap_or_default(),
            client_width: v.get("client_width").and_then(|x| x.as_i64()).unwrap_or_default(),
            client_height: v.get("client_height").and_then(|x| x.as_i64()).unwrap_or_default(),
            monitor: v.get("monitor").and_then(|x| x.as_i64()).unwrap_or_default(),
            minimized: v.get("minimized").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("id".into(), aylis::json::serde_json::Value::from(self.id));
        m.insert("title".into(), aylis::json::serde_json::Value::from(self.title.clone()));
        m.insert("process".into(), aylis::json::serde_json::Value::from(self.process.clone()));
        m.insert("process_id".into(), aylis::json::serde_json::Value::from(self.process_id));
        m.insert("class".into(), aylis::json::serde_json::Value::from(self.class.clone()));
        m.insert("x".into(), aylis::json::serde_json::Value::from(self.x));
        m.insert("y".into(), aylis::json::serde_json::Value::from(self.y));
        m.insert("width".into(), aylis::json::serde_json::Value::from(self.width));
        m.insert("height".into(), aylis::json::serde_json::Value::from(self.height));
        m.insert("client_x".into(), aylis::json::serde_json::Value::from(self.client_x));
        m.insert("client_y".into(), aylis::json::serde_json::Value::from(self.client_y));
        m.insert("client_width".into(), aylis::json::serde_json::Value::from(self.client_width));
        m.insert("client_height".into(), aylis::json::serde_json::Value::from(self.client_height));
        m.insert("monitor".into(), aylis::json::serde_json::Value::from(self.monitor));
        m.insert("minimized".into(), aylis::json::serde_json::Value::from(self.minimized));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for SystemWindow {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TextRange {
    pub start: i64,
    pub end: i64,
}

impl TextRange {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            start: v.get("start").and_then(|x| x.as_i64()).unwrap_or_default(),
            end: v.get("end").and_then(|x| x.as_i64()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("start".into(), aylis::json::serde_json::Value::from(self.start));
        m.insert("end".into(), aylis::json::serde_json::Value::from(self.end));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TextRange {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TextRect {
    pub start: i64,
    pub end: i64,
    pub left: f64,
    pub top: f64,
    pub width: Option<f64>,
    pub height: Option<f64>,
}

impl TextRect {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            start: v.get("start").and_then(|x| x.as_i64()).unwrap_or_default(),
            end: v.get("end").and_then(|x| x.as_i64()).unwrap_or_default(),
            left: v.get("left").and_then(|x| x.as_f64()).unwrap_or_default(),
            top: v.get("top").and_then(|x| x.as_f64()).unwrap_or_default(),
            width: v.get("width").and_then(|x| x.as_f64()),
            height: v.get("height").and_then(|x| x.as_f64()),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("start".into(), aylis::json::serde_json::Value::from(self.start));
        m.insert("end".into(), aylis::json::serde_json::Value::from(self.end));
        m.insert("left".into(), aylis::json::serde_json::Value::from(self.left));
        m.insert("top".into(), aylis::json::serde_json::Value::from(self.top));
        if let Some(x) = self.width {
            m.insert("width".into(), aylis::json::serde_json::Value::from(x));
        }
        if let Some(x) = self.height {
            m.insert("height".into(), aylis::json::serde_json::Value::from(x));
        }
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TextRect {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TextStyleRange {
    pub start: i64,
    pub end: i64,
    pub color: Option<aylis::prelude::Color>,
    pub fill: Option<aylis::prelude::Color>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikeout: bool,
    pub style: String,
}

impl TextStyleRange {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            start: v.get("start").and_then(|x| x.as_i64()).unwrap_or_default(),
            end: v.get("end").and_then(|x| x.as_i64()).unwrap_or_default(),
            color: v.get("color").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
            fill: v.get("fill").and_then(|x| x.as_str()).and_then(aylis::prelude::Color::from_hex),
            bold: v.get("bold").and_then(|x| x.as_bool()).unwrap_or_default(),
            italic: v.get("italic").and_then(|x| x.as_bool()).unwrap_or_default(),
            underline: v.get("underline").and_then(|x| x.as_bool()).unwrap_or_default(),
            strikeout: v.get("strikeout").and_then(|x| x.as_bool()).unwrap_or_default(),
            style: v.get("style").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("start".into(), aylis::json::serde_json::Value::from(self.start));
        m.insert("end".into(), aylis::json::serde_json::Value::from(self.end));
        if let Some(x) = self.color {
            m.insert("color".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        if let Some(x) = self.fill {
            m.insert("fill".into(), aylis::json::serde_json::Value::from(x.to_hex()));
        }
        m.insert("bold".into(), aylis::json::serde_json::Value::from(self.bold));
        m.insert("italic".into(), aylis::json::serde_json::Value::from(self.italic));
        m.insert("underline".into(), aylis::json::serde_json::Value::from(self.underline));
        m.insert("strikeout".into(), aylis::json::serde_json::Value::from(self.strikeout));
        m.insert("style".into(), aylis::json::serde_json::Value::from(self.style.clone()));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TextStyleRange {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct ThumbButton {
    pub icon: String,
    pub hint: String,
    pub hidden: bool,
    pub enabled: bool,
}

impl ThumbButton {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            icon: v.get("icon").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            hint: v.get("hint").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            hidden: v.get("hidden").and_then(|x| x.as_bool()).unwrap_or_default(),
            enabled: v.get("enabled").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("icon".into(), aylis::json::serde_json::Value::from(self.icon.clone()));
        m.insert("hint".into(), aylis::json::serde_json::Value::from(self.hint.clone()));
        m.insert("hidden".into(), aylis::json::serde_json::Value::from(self.hidden));
        m.insert("enabled".into(), aylis::json::serde_json::Value::from(self.enabled));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for ThumbButton {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}

/// Um registro do acesso tipado (no fio, um objeto JSON com os mesmos campos).
#[derive(Clone, Debug, PartialEq)]
pub struct TrayMenuItem {
    pub text: String,
    pub separator: bool,
    pub checked: bool,
    pub disabled: bool,
}

impl TrayMenuItem {
    /// O registro lido do JSON.
    pub fn from_json(v: &aylis::json::serde_json::Value) -> Self {
        Self {
            text: v.get("text").and_then(|x| x.as_str()).unwrap_or_default().to_string(),
            separator: v.get("separator").and_then(|x| x.as_bool()).unwrap_or_default(),
            checked: v.get("checked").and_then(|x| x.as_bool()).unwrap_or_default(),
            disabled: v.get("disabled").and_then(|x| x.as_bool()).unwrap_or_default(),
        }
    }

    /// O registro em JSON.
    pub fn to_json(&self) -> aylis::json::serde_json::Value {
        let mut m = aylis::json::serde_json::Map::new();
        m.insert("text".into(), aylis::json::serde_json::Value::from(self.text.clone()));
        m.insert("separator".into(), aylis::json::serde_json::Value::from(self.separator));
        m.insert("checked".into(), aylis::json::serde_json::Value::from(self.checked));
        m.insert("disabled".into(), aylis::json::serde_json::Value::from(self.disabled));
        aylis::json::serde_json::Value::Object(m)
    }

    /// A lista em JSON, como a tela grava.
    pub fn list_text(items: &[Self]) -> String {
        aylis::json::serde_json::Value::Array(items.iter().map(Self::to_json).collect()).to_string()
    }

    /// A lista do texto com o JSON (vazia se não é uma lista).
    pub fn list_from_text(text: &str) -> Vec<Self> {
        aylis::json::serde_json::from_str::<aylis::json::serde_json::Value>(text).ok().and_then(|j| j.as_array().map(|a| a.iter().map(Self::from_json).collect())).unwrap_or_default()
    }
}

impl Default for TrayMenuItem {
    fn default() -> Self {
        Self::from_json(&aylis::json::serde_json::Value::Null)
    }
}
include!("components/classes/ActivityIndicator.rs");
include!("components/classes/ApplicationEvents.rs");
include!("components/classes/Breadcrumb.rs");
include!("components/classes/Button.rs");
include!("components/classes/CheckBox.rs");
include!("components/classes/Chip.rs");
include!("components/classes/Circle.rs");
include!("components/classes/ComboBox.rs");
include!("components/classes/CropBox.rs");
include!("components/classes/Edit.rs");
include!("components/classes/Ellipse.rs");
include!("components/classes/FlowLayout.rs");
include!("components/classes/Form.rs");
include!("components/classes/Frame.rs");
include!("components/classes/FrameTimer.rs");
include!("components/classes/FrameView.rs");
include!("components/classes/Icon.rs");
include!("components/classes/Image.rs");
include!("components/classes/Label.rs");
include!("components/classes/Layout.rs");
include!("components/classes/LevelMeter.rs");
include!("components/classes/MediaCard.rs");
include!("components/classes/Memo.rs");
include!("components/classes/MenuItem.rs");
include!("components/classes/Panel.rs");
include!("components/classes/Path.rs");
include!("components/classes/PopupMenu.rs");
include!("components/classes/ProgressBar.rs");
include!("components/classes/RecordButton.rs");
include!("components/classes/Rectangle.rs");
include!("components/classes/Screen.rs");
include!("components/classes/ScreenLayout.rs");
include!("components/classes/ScrollBox.rs");
include!("components/classes/SegmentedControl.rs");
include!("components/classes/Splitter.rs");
include!("components/classes/Switch.rs");
include!("components/classes/TabControl.rs");
include!("components/classes/TabItem.rs");
include!("components/classes/Taskbar.rs");
include!("components/classes/TextRecognizer.rs");
include!("components/classes/TitleBar.rs");
include!("components/classes/ToastStack.rs");
include!("components/classes/TrackBar.rs");
include!("components/classes/TrayIcon.rs");
include!("components/classes/Waveform.rs");
include!("components/classes/WindowSettings.rs");
include!("components/forms/main.rs");
include!("components/forms/settings.rs");
include!("components/forms/player.rs");
include!("components/forms/viewer.rs");
include!("components/forms/export.rs");
include!("components/forms/picker.rs");
include!("components/forms/settings_general.rs");
include!("components/forms/settings_onrecord.rs");
include!("components/forms/settings_files.rs");
include!("components/forms/settings_video.rs");
include!("components/forms/settings_audio.rs");
include!("components/forms/settings_replay.rs");
include!("components/forms/settings_hotkeys.rs");
include!("components/forms/settings_devices.rs");
include!("components/forms/settings_transcribe.rs");
include!("components/forms/settings_updates.rs");
include!("components/forms/settings_about.rs");
include!("components/forms/picker_window_card.rs");
include!("components/forms/picker_area_button.rs");
include!("components/forms/main_source_row.rs");
include!("components/forms/main_legend_row.rs");
include!("components/forms/library_group.rs");
include!("components/forms/library_rec_card.rs");
include!("components/forms/library_folder_card.rs");
include!("components/forms/player_info_section.rs");
include!("components/forms/player_info_row.rs");
include!("components/forms/player_view_option.rs");
include!("components/forms/player_track_card.rs");
include!("components/forms/player_turn.rs");
include!("components/forms/player_speaker_edit.rs");
include!("components/forms/settings_parts_hidden_folder.rs");
include!("components/forms/settings_parts_device_group.rs");
include!("components/forms/settings_parts_device_row.rs");
include!("components/forms/settings_parts_queue_row.rs");
include!("components/forms/settings_parts_about_item.rs");
include!("components/forms/settings_parts_hotkey_card.rs");
include!("components/forms/settings_parts_vt_level.rs");
include!("components/forms/settings_parts_slider_tick.rs");
include!("components/forms/export_pill.rs");
include!("components/forms/export_tick.rs");
include!("components/forms/export_part_label.rs");
include!("components/forms/view_confirm.rs");
include!("components/forms/print.rs");
include!("components/forms/pin.rs");
include!("components/forms/rec_indicator.rs");
include!("components/forms/area_frame.rs");
include!("components/forms/area_button.rs");
include!("components/forms/area_select.rs");
