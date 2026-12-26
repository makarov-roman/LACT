use crate::{
    I18N,
    app::{
        components::info_row::{InfoRow, InfoRowExt},
        utils::{
            ext::FlowBoxExt,
            formatting::{self, Mono},
        },
    },
};
use adw::prelude::*;
use i18n_embed_fl::fl;
use lact_schema::DeviceStats;
use relm4::{
    ComponentParts, ComponentSender, FactorySender, RelmWidgetExt, css,
    factory::{DynamicIndex, FactoryComponent, FactoryVecDeque},
};
use std::sync::Arc;

const VALUES_PER_LINE: u32 = 4;
const DETAILS_PER_LINE: u32 = 2;
const PRIMARY_TEMP_THRESHOLD: usize = 3;

pub struct GpuStatsSection {
    stats_to_show: Vec<GpuStat>,
    vram_clock_ratio: f64,
    values: FactoryVecDeque<StatItem>,
    details: FactoryVecDeque<StatItem>,
    extra: FactoryVecDeque<ExtraStatItem>,
}

#[derive(Debug)]
pub enum GpuStatsSectionMsg {
    VramClockRatio(f64),
    Stats(Arc<DeviceStats>),
}

#[relm4::component(pub)]
impl relm4::SimpleComponent for GpuStatsSection {
    type Init = Vec<GpuStat>;
    type Input = GpuStatsSectionMsg;
    type Output = ();

    view! {
        gtk::ListBoxRow {
            set_activatable: false,
            set_selectable: false,
            add_css_class: "gpu-stats-section",
            #[watch]
            set_visible: !model.values.is_empty() || model.has_details(),

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,

                #[local_ref]
                values -> gtk::FlowBox {
                    set_homogeneous: true,
                    set_min_children_per_line: VALUES_PER_LINE,
                    set_max_children_per_line: VALUES_PER_LINE,
                    set_selection_mode: gtk::SelectionMode::None,
                    #[watch]
                    set_visible: !model.values.is_empty(),
                },

                #[local_ref]
                details -> gtk::FlowBox {
                    set_homogeneous: true,
                    #[watch]
                    set_min_children_per_line: model.details_per_line(),
                    #[watch]
                    set_max_children_per_line: model.details_per_line(),
                    set_selection_mode: gtk::SelectionMode::None,
                    #[watch]
                    set_visible: model.has_details(),

                    append_child = &InfoRow {
                        set_name: if model.stats_to_show.contains(&GpuStat::ExtraClocks) {
                            fl!(I18N, "extra-clocks")
                        } else {
                            fl!(I18N, "stat-other-temperatures")
                        },
                        #[watch]
                        set_value: model
                            .extra
                            .iter()
                            .map(|ExtraStatItem(item)| format!("{}: {}", item.name, item.value))
                            .collect::<Vec<_>>()
                            .join(", "),
                        set_icon: "go-down-symbolic".to_owned(),

                        #[name = "extra_popover"]
                        set_popover = &gtk::Popover {
                            model.extra.widget().clone() -> gtk::ListBox {
                                set_selection_mode: gtk::SelectionMode::None,
                            },
                        },

                        connect_clicked[extra_popover] => move |_| {
                            extra_popover.popup();
                        },
                    } -> extra_item: gtk::FlowBoxChild {
                        set_halign: gtk::Align::Start,
                        #[watch]
                        set_visible: !model.extra.is_empty(),
                    },
                },
            },
        }
    }

    fn init(
        stats_to_show: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = Self {
            stats_to_show,
            vram_clock_ratio: 1.0,
            values: FactoryVecDeque::builder().launch_default().detach(),
            details: FactoryVecDeque::builder().launch_default().detach(),
            extra: FactoryVecDeque::builder().launch_default().detach(),
        };
        let values = model.values.widget();
        let details = model.details.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>) {
        match msg {
            GpuStatsSectionMsg::VramClockRatio(ratio) => self.vram_clock_ratio = ratio,
            GpuStatsSectionMsg::Stats(stats) => {
                let (mut values, mut details, mut extra) = (vec![], vec![], vec![]);
                for stat in &self.stats_to_show {
                    match stat.display() {
                        GpuStatDisplay::Value => &mut values,
                        GpuStatDisplay::Details => &mut details,
                        GpuStatDisplay::Extra => &mut extra,
                    }
                    .extend(stat.items(&stats, self.vram_clock_ratio));
                }
                update_items(&mut self.values, values);
                update_items(&mut self.details, details);
                update_items(&mut self.extra, extra);
            }
        }
    }
}

impl GpuStatsSection {
    pub fn has_data(&self, stats: &DeviceStats) -> bool {
        self.stats_to_show
            .iter()
            .any(|stat| !stat.items(stats, self.vram_clock_ratio).is_empty())
    }

    fn has_details(&self) -> bool {
        !self.details.is_empty() || !self.extra.is_empty()
    }

    fn details_per_line(&self) -> u32 {
        if self.details.is_empty() || self.extra.is_empty() {
            1
        } else {
            DETAILS_PER_LINE
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuStat {
    GpuClock,
    GpuClockTarget,
    GpuVoltage,
    GpuUsage,
    ExtraClocks,
    Throttling,
    VramClock,
    VramUsage,
    /// Takes the place of `VramUsage` on GPUs which don't report a VRAM clock.
    VramUsageWithoutClock,
    PowerUsage,
    Temperature,
    OtherTemperatures,
    FanSpeed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GpuStatDisplay {
    Value,
    Details,
    Extra,
}

impl GpuStat {
    fn display(self) -> GpuStatDisplay {
        match self {
            Self::Throttling => GpuStatDisplay::Details,
            Self::ExtraClocks | Self::OtherTemperatures => GpuStatDisplay::Extra,
            Self::GpuClock
            | Self::GpuClockTarget
            | Self::GpuVoltage
            | Self::GpuUsage
            | Self::VramClock
            | Self::VramUsage
            | Self::VramUsageWithoutClock
            | Self::PowerUsage
            | Self::Temperature
            | Self::FanSpeed => GpuStatDisplay::Value,
        }
    }

    fn items(self, stats: &DeviceStats, vram_clock_ratio: f64) -> Vec<StatItem> {
        let clocks = &stats.clockspeed;
        let has_vram_clock = clocks.vram_clockspeed.is_some();

        let items = match self {
            Self::GpuClock => vec![clocks.gpu_clockspeed.map(|clock| {
                StatItem::new(
                    fl!(I18N, "stat-clock"),
                    formatting::fmt_clockspeed(Some(clock), 1.0),
                )
            })],
            Self::GpuClockTarget => vec![clocks.target_gpu_clockspeed.map(|clock| {
                StatItem::new(
                    fl!(I18N, "stat-target-clock"),
                    formatting::fmt_current_gfxclk(clock),
                )
            })],
            Self::GpuVoltage => vec![stats.voltage.gpu.map(|voltage| {
                StatItem::new(
                    fl!(I18N, "voltage"),
                    format!("{} {}", Mono::uint(voltage), fl!(I18N, "mv")),
                )
            })],
            Self::GpuUsage => vec![stats.busy_percent.map(|percent| {
                StatItem::new(
                    fl!(I18N, "stat-usage"),
                    formatting::fmt_percent(f64::from(percent) / 100.0),
                )
            })],
            Self::ExtraClocks => clocks
                .sensors
                .iter()
                .map(|(name, clock)| {
                    Some(StatItem::new(
                        name.clone(),
                        formatting::fmt_clockspeed(Some(*clock), 1.0),
                    ))
                })
                .collect(),
            Self::Throttling => vec![Some(StatItem {
                name: fl!(I18N, "throttling"),
                value: formatting::fmt_throttling_text(stats),
                warning: stats
                    .throttle_info
                    .as_ref()
                    .is_some_and(|info| !info.is_empty()),
            })],
            Self::VramClock => vec![clocks.vram_clockspeed.map(|clock| {
                StatItem::new(
                    fl!(I18N, "stat-clock"),
                    formatting::fmt_clockspeed(Some(clock), vram_clock_ratio),
                )
            })],
            Self::VramUsage if has_vram_clock => {
                vram_usage(stats, fl!(I18N, "stat-allocated"), fl!(I18N, "stat-usage"))
            }
            Self::VramUsageWithoutClock if !has_vram_clock => vram_usage(
                stats,
                fl!(I18N, "vram-section"),
                fl!(I18N, "stat-vram-usage"),
            ),
            Self::VramUsage | Self::VramUsageWithoutClock => vec![],
            Self::PowerUsage => power_usage(stats),
            Self::Temperature
                if stats
                    .temps
                    .values()
                    .all(|entry| entry.value.current.is_none()) =>
            {
                vec![Some(StatItem::new(
                    fl!(I18N, "gpu-temp"),
                    fl!(I18N, "no-sensors-found"),
                ))]
            }
            Self::Temperature => temperatures(stats, true),
            Self::OtherTemperatures => temperatures(stats, false),
            Self::FanSpeed => vec![Some(StatItem::new(
                fl!(I18N, "stat-fan"),
                formatting::fmt_fan_speed(stats, true)
                    .unwrap_or_else(|| fl!(I18N, "no-fan-detected")),
            ))],
        };

        items.into_iter().flatten().collect()
    }
}

fn vram_usage(
    stats: &DeviceStats,
    allocated_name: String,
    usage_name: String,
) -> Vec<Option<StatItem>> {
    let vram = &stats.vram;

    vec![
        vram.used
            .map(|used| StatItem::new(allocated_name, formatting::fmt_gibibytes(used))),
        vram.used
            .zip(vram.total.filter(|total| *total != 0))
            .map(|(used, total)| {
                StatItem::new(
                    usage_name,
                    formatting::fmt_percent(used as f64 / total as f64),
                )
            }),
        vram.gtt_used
            .map(|used| StatItem::new("GTT".to_owned(), formatting::fmt_gibibytes(used))),
    ]
}

fn power_usage(stats: &DeviceStats) -> Vec<Option<StatItem>> {
    let power = &stats.power;
    let draw = power
        .current
        .filter(|value| *value != 0.0)
        .or(power.average)
        .or(power.current);

    vec![
        draw.map(|draw| {
            StatItem::new(
                fl!(I18N, "stat-power-draw"),
                format!("{} {}", Mono::float(draw, 1), fl!(I18N, "watt")),
            )
        }),
        draw.zip(power.cap_current.filter(|value| *value != 0.0))
            .map(|(draw, limit)| {
                StatItem::new(
                    fl!(I18N, "stat-usage"),
                    formatting::fmt_percent(draw / limit),
                )
            }),
    ]
}

fn temperatures(stats: &DeviceStats, primary: bool) -> Vec<Option<StatItem>> {
    let all_primary = stats.temps.len() <= PRIMARY_TEMP_THRESHOLD;

    stats
        .temps
        .iter()
        .filter(|(_, entry)| (all_primary || entry.primary) == primary)
        .map(|(key, entry)| {
            Some(StatItem::new(
                formatting::human_temperature_key(key),
                format!("{}°C", Mono::float(entry.value.current?, 0)),
            ))
        })
        .collect()
}

#[derive(Debug)]
struct StatItem {
    name: String,
    value: String,
    warning: bool,
}

impl StatItem {
    fn new(name: String, value: String) -> Self {
        Self {
            name,
            value,
            warning: false,
        }
    }
}

#[relm4::factory]
impl FactoryComponent for StatItem {
    type ParentWidget = gtk::FlowBox;
    type Init = Self;
    type Input = ();
    type Output = ();
    type CommandOutput = ();

    view! {
        InfoRow {
            set_valign: gtk::Align::Start,
            #[watch]
            set_name: self.name.clone(),
            #[watch]
            set_value: self.value.clone(),
            #[watch]
            set_value_css_classes: if self.warning { &[css::WARNING] } else { &[] },
            #[watch]
            set_tooltip_markup: Some(&self.value),
        }
    }

    fn init_model(init: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        init
    }
}

struct ExtraStatItem(StatItem);

impl From<StatItem> for ExtraStatItem {
    fn from(item: StatItem) -> Self {
        Self(item)
    }
}

#[relm4::factory]
impl FactoryComponent for ExtraStatItem {
    type ParentWidget = gtk::ListBox;
    type Init = StatItem;
    type Input = ();
    type Output = ();
    type CommandOutput = ();

    view! {
        gtk::ListBoxRow {
            set_activatable: false,
            set_selectable: false,

            gtk::Box {
                set_spacing: 20,
                set_margin_all: 5,

                gtk::Label {
                    set_hexpand: true,
                    set_halign: gtk::Align::Start,
                    add_css_class: css::DIM_LABEL,
                    #[watch]
                    set_label: &self.0.name,
                },

                gtk::Label {
                    set_use_markup: true,
                    #[watch]
                    set_label: &self.0.value,
                },
            }
        }
    }

    fn init_model(init: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        Self(init)
    }
}

fn update_items<T>(items: &mut FactoryVecDeque<T>, new_items: Vec<StatItem>)
where
    T: FactoryComponent<Init = StatItem, Index = DynamicIndex> + From<StatItem>,
{
    let mut items = items.guard();
    while items.len() > new_items.len() {
        items.pop_back();
    }
    for (index, new_item) in new_items.into_iter().enumerate() {
        match items.get_mut(index) {
            Some(item) => *item = new_item.into(),
            None => {
                items.push_back(new_item);
            }
        }
    }
}
