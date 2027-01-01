pub mod plot;
mod plot_component;
mod plots_bin;
pub mod stat;
pub mod stats_table;

use crate::app::{
    APP_BROKER, components::checkbox_button::CheckboxButton, msg::AppMsg,
    pages::graphs_page::plots_bin::PlotsBin, utils::formatting::fmt_duration,
};
use crate::{CONFIG, I18N};
use adw::prelude::*;
use anyhow::Context;
use i18n_embed_fl::fl;
use jiff::SignedDuration;
use lact_schema::DeviceStats;
use plot_component::{PlotComponent, PlotComponentConfig, PlotComponentMsg};
use relm4::{
    ComponentController, ComponentParts, ComponentSender, RelmWidgetExt,
    binding::{ConnectBinding, F64Binding},
    css,
    prelude::{DynamicIndex, FactoryVecDeque},
};
use relm4_components::save_dialog::{
    SaveDialog, SaveDialogMsg, SaveDialogResponse, SaveDialogSettings,
};
use stat::{StatType, StatsData};
use stats_table::{StatsTable, StatsTableMsg};
use std::{
    cell::Cell,
    fs::File,
    io::{BufWriter, Write},
    path::Path,
    rc::Rc,
    sync::{Arc, RwLock},
};

/// How long the collected data is kept, unless the graphs show a longer period.
/// The extra second is needed to always have the full 10 minutes.
const RETENTION_SECONDS: f64 = 601.0;

pub struct GraphsPage {
    time_period_seconds_adj: gtk::Adjustment,
    gpu_id: Option<String>,
    show_stats_table: bool,
    plots_per_row: F64Binding,
    vram_clock_ratio: f64,
    plots: FactoryVecDeque<PlotComponent>,
    stats_data: Arc<RwLock<StatsData>>,
    stats_table: relm4::Controller<StatsTable>,
}

#[derive(Debug)]
pub enum GraphsPageMsg {
    Stats {
        stats: Arc<DeviceStats>,
        /// Fill for initial message
        selected_gpu_id: Option<String>,
    },
    VramClockRatio(f64),
    NotifyPlotsPerRow,
    SwapPlots(DynamicIndex, DynamicIndex),
    RemovePlot(DynamicIndex),
    AddPlot,
    SetConfig(Vec<Vec<StatType>>),
    ResetPlots,
    ClearData,
    ShowStatsTable(bool),
    SaveConfig,
    ExportData,
}

#[relm4::component(pub)]
impl relm4::Component for GraphsPage {
    type Init = ();
    type Input = GraphsPageMsg;
    type Output = ();
    type CommandOutput = ();

    view! {
        #[root]
        adw::ToolbarView {
            add_css_class: "graphs-page",

            add_top_bar = &gtk::Box {
                set_spacing: 10,
                set_margin_horizontal: 10,
                set_margin_top: 5,

                #[name = "graphs_menu_button"]
                gtk::MenuButton {
                    set_label: &fl!(I18N, "graphs"),

                    #[wrap(Some)]
                    set_popover = &gtk::Popover {
                        gtk::Box {
                            set_orientation: gtk::Orientation::Vertical,
                            set_spacing: 10,

                            gtk::Box {
                                set_spacing: 10,

                                gtk::Label {
                                    set_label: &fl!(I18N, "graphs-per-row"),
                                    set_hexpand: true,
                                    set_xalign: 0.0,
                                },

                                gtk::SpinButton {
                                    set_numeric: true,
                                    set_snap_to_ticks: true,
                                    set_range: (1.0, 5.0),
                                    set_increments: (1.0, 1.0),
                                    bind: &model.plots_per_row,
                                    connect_value_notify => GraphsPageMsg::NotifyPlotsPerRow,
                                },
                            },

                            gtk::Box {
                                set_spacing: 10,

                                gtk::Label {
                                    set_label: &fl!(I18N, "time-period-seconds"),
                                    set_hexpand: true,
                                    set_xalign: 0.0,
                                },

                                gtk::SpinButton {
                                    set_adjustment: &model.time_period_seconds_adj,
                                    connect_value_notify => GraphsPageMsg::NotifyPlotsPerRow,
                                },
                            },

                            gtk::Box {
                                set_spacing: 5,
                                set_homogeneous: true,

                                gtk::Button {
                                    set_label: &fl!(I18N, "add-graph"),
                                    connect_clicked => GraphsPageMsg::AddPlot,
                                },

                                gtk::Button {
                                    set_label: &fl!(I18N, "default-button"),
                                    set_tooltip: &fl!(I18N, "reset-all-graphs-tooltip"),
                                    add_css_class: css::DESTRUCTIVE_ACTION,
                                    connect_clicked[graphs_menu_button] => move |_| {
                                        graphs_menu_button.popdown();
                                        APP_BROKER.send(AppMsg::ResetGraphs);
                                    },
                                },
                            },
                        },
                    },
                },

                gtk::Box {
                    set_spacing: 10,
                    set_hexpand: true,
                    set_halign: gtk::Align::End,

                    gtk::Label {
                        #[watch]
                        set_label: &fl!(I18N, "collected-duration", duration = fmt_duration(model.collected_duration())),
                        #[watch]
                        set_visible: model.show_stats_table,
                        add_css_class: css::DIM_LABEL,
                        add_css_class: css::NUMERIC,
                    },

                    gtk::Button {
                        set_label: &fl!(I18N, "clear-graphs-data"),
                        set_tooltip: &fl!(I18N, "clear-graphs-data-tooltip"),
                        connect_clicked => GraphsPageMsg::ClearData,
                    },

                    gtk::Button {
                        set_label: &fl!(I18N, "export-csv"),
                        connect_clicked => GraphsPageMsg::ExportData,
                    },

                    #[template]
                    CheckboxButton {
                        set_label: Some(&fl!(I18N, "statistics")),
                        #[watch]
                        #[block_signal(toggle_stats_table_handler)]
                        set_active: model.show_stats_table,
                        connect_toggled[sender] => move |button| {
                            sender.input(GraphsPageMsg::ShowStatsTable(button.is_active()));
                        } @ toggle_stats_table_handler,
                    },
                },
            },

            #[wrap(Some)]
            #[name = "paned"]
            set_content = &gtk::Paned {
                // The position is counted from the left, so the width of the table
                // can only be restored once the total width is known.
                connect_max_position_notify => move |paned| {
                    if !paned.is_position_set() {
                        paned.set_position(stats_table_position(paned));
                    }
                },
                connect_position_notify[sender, drag_start_width] => move |paned| {
                    if !paned.is_position_set() {
                        return;
                    }

                    // Only dragging can close a side, but not resizing the window
                    let is_resized = last_width.replace(paned.width()) != paned.width();
                    let position = snap_position(paned, paned.position(), !is_resized);
                    paned.set_position(position);

                    let is_table_open = position < paned.max_position();
                    let is_table_toggled = is_table_open != CONFIG.read().show_stats_table;
                    if is_table_open && position > 0 {
                        CONFIG.write().stats_table_width = paned.width() - position;
                    } else if position == 0 || is_table_toggled {
                        CONFIG.write().stats_table_width = drag_start_width.get();
                    }
                    if is_table_toggled {
                        sender.input(GraphsPageMsg::ShowStatsTable(is_table_open));
                    }
                },

                // Closing a side restores the width from before the drag
                add_controller = gtk::GestureDrag {
                    set_propagation_phase: gtk::PropagationPhase::Capture,
                    connect_drag_begin => move |_, _, _| {
                        drag_start_width.set(CONFIG.read().stats_table_width);
                    },
                },

                #[wrap(Some)]
                set_start_child = &gtk::ScrolledWindow {
                    #[local_ref]
                    plots_bin -> PlotsBin {
                        set_margin_all: 10,
                        set_margin_end: 4,

                        model.plots.widget() {
                            set_row_spacing: 10,
                            set_column_spacing: 10,
                            set_column_homogeneous: true,
                        },
                    },
                },

                #[wrap(Some)]
                set_end_child = model.stats_table.widget(),
            },
        },
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let time_period_seconds_adj = gtk::Adjustment::new(60.0, 10.0, 3600.0, 1.0, 1.0, 0.0);

        if let Some(time_period) = CONFIG.read().plots_time_period {
            time_period_seconds_adj.set_value(time_period as f64);
        }

        let stats_data = Arc::new(RwLock::new(StatsData::default()));
        let plots_per_row = F64Binding::new(2.0);

        if let Some(plot_count) = CONFIG.read().plots_per_row {
            plots_per_row.set_value(plot_count as f64);
        }

        let plots = FactoryVecDeque::builder()
            .launch_default()
            .forward(sender.input_sender(), |x| x);

        let stats_table = StatsTable::builder().launch(stats_data.clone()).detach();
        let last_width = Cell::new(0);
        let drag_start_width = Rc::new(Cell::new(CONFIG.read().stats_table_width));

        let model = Self {
            time_period_seconds_adj,
            plots_per_row,
            show_stats_table: CONFIG.read().show_stats_table,
            plots,
            gpu_id: None,
            vram_clock_ratio: 1.0,
            stats_data,
            stats_table,
        };

        let plots_bin = PlotsBin::new().unwrap(); // TODO error

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update_with_view(
        &mut self,
        widgets: &mut Self::Widgets,
        msg: Self::Input,
        sender: ComponentSender<Self>,
        _root: &Self::Root,
    ) {
        match msg {
            GraphsPageMsg::VramClockRatio(ratio) => {
                self.vram_clock_ratio = ratio;
            }
            GraphsPageMsg::Stats {
                stats,
                selected_gpu_id,
            } => {
                if let Some(selected_gpu_id) = selected_gpu_id {
                    self.stats_data.write().unwrap().clear();

                    let config = CONFIG.read();
                    let plots_config = config
                        .gpus
                        .get(&selected_gpu_id)
                        .map(|config| config.plots.clone())
                        .filter(|plots| !plots.is_empty())
                        .unwrap_or_else(default_plots);

                    self.gpu_id = Some(selected_gpu_id);
                    sender.input(GraphsPageMsg::SetConfig(plots_config));
                }

                let mut data = self.stats_data.write().unwrap();
                data.update(&stats, self.vram_clock_ratio);

                let time_period_seconds = self.time_period_seconds_adj.value() * 1.1; // Leave some to avoid cutting off the graph
                data.trim(SignedDuration::from_secs_f64(
                    time_period_seconds.max(RETENTION_SECONDS),
                ));
            }
            GraphsPageMsg::SetConfig(configured_plots) => {
                let mut plots = self.plots.guard();
                plots.clear();

                for stats in configured_plots {
                    plots.push_back(PlotComponentConfig {
                        selected_stats: stats,
                        data: self.stats_data.clone(),
                        plots_per_row: self.plots_per_row.clone(),
                        time_period: self.time_period_seconds_adj.clone(),
                    });
                }
            }
            GraphsPageMsg::ResetPlots => {
                sender.input(GraphsPageMsg::SetConfig(default_plots()));
                sender.input(GraphsPageMsg::SaveConfig);
            }
            GraphsPageMsg::ClearData => self.stats_data.write().unwrap().clear_history(),
            GraphsPageMsg::ShowStatsTable(show) => {
                self.show_stats_table = show;
                CONFIG.write().edit(|config| config.show_stats_table = show);
                widgets
                    .paned
                    .set_position(stats_table_position(&widgets.paned));
            }
            GraphsPageMsg::NotifyPlotsPerRow => {
                self.update_plots_layout();
                sender.input(GraphsPageMsg::SaveConfig);
            }
            GraphsPageMsg::RemovePlot(index) => {
                self.plots.guard().remove(index.current_index());
                sender.input(GraphsPageMsg::SaveConfig);
            }
            GraphsPageMsg::AddPlot => {
                self.plots.guard().push_back(PlotComponentConfig {
                    selected_stats: vec![],
                    data: self.stats_data.clone(),
                    plots_per_row: self.plots_per_row.clone(),
                    time_period: self.time_period_seconds_adj.clone(),
                });
                sender.input(GraphsPageMsg::SaveConfig);
            }
            GraphsPageMsg::SwapPlots(left, right) => {
                self.plots
                    .guard()
                    .swap(left.current_index(), right.current_index());
                sender.input(GraphsPageMsg::SaveConfig);
            }
            GraphsPageMsg::SaveConfig => {
                if let Some(gpu_id) = self.gpu_id.clone() {
                    CONFIG.write().edit(|config| {
                        config.gpus.entry(gpu_id).or_default().plots = self
                            .plots
                            .iter()
                            .map(|plot| plot.selected_stats())
                            .collect();

                        config.plots_time_period =
                            Some(self.time_period_seconds_adj.value() as u64);
                        config.plots_per_row = Some(self.plots_per_row.value() as u64);
                    });
                }
            }
            GraphsPageMsg::ExportData => {
                let settings = SaveDialogSettings {
                    cancel_label: "Cancel".to_owned(),
                    accept_label: "Save".to_owned(),
                    create_folders: true,
                    is_modal: true,
                    filters: vec![],
                };

                let save_dialog = SaveDialog::builder().launch(settings);
                save_dialog.emit(SaveDialogMsg::SaveAs(format!(
                    "LACT-stats-{}.csv",
                    jiff::ZonedDateTime::now().strftime("%Y%m%d-%H%M%S")
                )));
                let save_dialog_stream = save_dialog.into_stream();

                let data = self.stats_data.clone();
                relm4::spawn(async move {
                    if let Some(SaveDialogResponse::Accept(path)) =
                        save_dialog_stream.recv_one().await
                    {
                        let data = data.read().unwrap();
                        if let Err(err) = export_to_file(&data, &path) {
                            APP_BROKER.send(AppMsg::Error(Arc::new(err)));
                        }
                    }
                });
            }
        }

        self.stats_table.emit(StatsTableMsg::Update);

        // The minimum width of the graphs depends on their number
        let paned = &widgets.paned;
        if paned.is_position_set() {
            paned.set_position(snap_position(paned, paned.position(), false));
        }

        self.update_view(widgets, sender);
        self.queue_plots_draw();
    }
}

impl GraphsPage {
    fn update_plots_layout(&mut self) {
        let mut guard = self.plots.guard();

        // This is an ugly workaround because it's not possible to manually trigger a re-layout of the grid factory

        let mut plots = Vec::with_capacity(guard.len());

        while let Some(element) = guard.pop_front() {
            plots.push(element);
        }

        for plot in plots {
            guard.push_back(plot.into_config());
        }
    }

    fn collected_duration(&self) -> SignedDuration {
        let data = self.stats_data.read().unwrap();
        SignedDuration::from_secs(
            data.last_timestamp()
                .unwrap_or_default()
                .duration_since(data.first_timestamp().unwrap_or_default())
                .as_secs(),
        )
    }

    fn queue_plots_draw(&self) {
        self.plots.broadcast(PlotComponentMsg::Redraw);
    }
}

fn stats_table_position(paned: &gtk::Paned) -> i32 {
    let config = CONFIG.read();
    if config.show_stats_table {
        snap_position(paned, paned.width() - config.stats_table_width, false)
    } else {
        paned.max_position()
    }
}

/// Keeps both sides at their minimum width, or closes a side
/// if it is dragged past half of its minimum width.
fn snap_position(paned: &gtk::Paned, position: i32, can_close: bool) -> i32 {
    let max_position = paned.max_position();
    if position == 0 || position == max_position {
        return position;
    }

    let min_width = |child: Option<gtk::Widget>| {
        child.map_or(0, |child| child.measure(gtk::Orientation::Horizontal, -1).0)
    };
    let graphs_width = min_width(
        paned
            .start_child()
            .and_downcast::<gtk::ScrolledWindow>()
            .and_then(|graphs| graphs.child()),
    );
    let table_width = min_width(paned.end_child());

    if can_close && position < graphs_width / 2 {
        0
    } else if can_close && max_position - position < table_width / 2 {
        max_position
    } else {
        position
            .max(graphs_width)
            .min(max_position - table_width)
            .max(0)
    }
}

fn default_plots() -> Vec<Vec<StatType>> {
    vec![
        vec![
            StatType::Temperature("GPU".into()),
            StatType::Temperature("GPU Hotspot".into()),
            StatType::Temperature("VRAM".into()),
            StatType::Temperature("edge".into()),
            StatType::Temperature("junction".into()),
            StatType::Temperature("mem".into()),
        ],
        vec![
            StatType::GpuClock,
            StatType::GpuTargetClock,
            StatType::VramClock,
        ],
        vec![StatType::FanPwm, StatType::FanRpm],
        vec![
            StatType::PowerAverage,
            StatType::PowerCurrent,
            StatType::PowerCap,
        ],
    ]
}

fn export_to_file(data: &StatsData, path: &Path) -> anyhow::Result<()> {
    let file = File::create(path).context("Could not create file")?;
    let mut output = BufWriter::new(file);

    let header = data
        .list_stats()
        .map(|stat| stat.display())
        .collect::<Vec<_>>()
        .join(",");
    writeln!(output, "timestamp,{header}")?;

    let mut all_stats = data
        .all_stats()
        .values()
        .map(|points| points.iter().peekable())
        .collect::<Vec<_>>();

    // Some stats can be missing at a given time
    while let Some(timestamp) = all_stats
        .iter_mut()
        .filter_map(|points| points.peek())
        .map(|(timestamp, _)| *timestamp)
        .min()
    {
        write!(output, "{timestamp}")?;

        for points in &mut all_stats {
            write!(output, ",")?;
            if let Some((_, value)) = points.next_if(|(point, _)| *point == timestamp) {
                write!(output, "{value}")?;
            }
        }

        writeln!(output)?;
    }

    output.flush()?;

    Ok(())
}
