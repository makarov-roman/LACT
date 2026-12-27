use super::stat::{StatSeriesRef, StatType, StatsData};
use crate::{CONFIG, I18N};
use adw::prelude::*;
use gtk::gio;
use i18n_embed_fl::fl;
use jiff::Timestamp;
use relm4::{
    ComponentParts, ComponentSender, RelmObjectExt, RelmWidgetExt,
    binding::{Binding, StringBinding},
    css,
    typed_view::column::{RelmColumn, TypedColumnView},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

const ACTION_GROUP: &str = "stats-table";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatsColumn {
    Minimum,
    Average,
    Median,
    Maximum,
    Low10,
    Low1,
    Low01,
}

impl StatsColumn {
    pub const DEFAULT: [Self; 3] = [Self::Minimum, Self::Average, Self::Maximum];

    /// Returns `None` if there are not enough values
    fn calculate(self, values: &mut [f64]) -> Option<f64> {
        match self {
            Self::Minimum => values.iter().copied().reduce(f64::min),
            Self::Average => {
                (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
            }
            Self::Median => value_at_fraction(values, 2),
            Self::Maximum => values.iter().copied().reduce(f64::max),
            Self::Low10 => value_at_fraction(values, 10),
            Self::Low1 => value_at_fraction(values, 100),
            Self::Low01 => value_at_fraction(values, 1000),
        }
    }
}

/// Returns the value that `1 / fraction` of all values are lower than
fn value_at_fraction(values: &mut [f64], fraction: usize) -> Option<f64> {
    (values.len() >= fraction).then(|| {
        let index = values.len() / fraction;
        *values.select_nth_unstable_by(index, f64::total_cmp).1
    })
}

pub struct StatsTable {
    data: Arc<RwLock<StatsData>>,
    rows: TypedColumnView<StatRow, gtk::NoSelection>,
}

#[derive(Debug)]
pub enum StatsTableMsg {
    Update,
    ColumnsChanged,
}

#[relm4::component(pub)]
impl relm4::Component for StatsTable {
    type Init = Arc<RwLock<StatsData>>;
    type Input = StatsTableMsg;
    type Output = ();
    type CommandOutput = ();

    view! {
        gtk::ScrolledWindow {
            set_overflow: gtk::Overflow::Hidden,
            set_min_content_width: 250,
            set_margin_all: 10,
            set_margin_start: 4,
            add_css_class: css::CARD,
            add_css_class: "stats-table",
            insert_action_group: (ACTION_GROUP, Some(&actions)),
            connect_map => StatsTableMsg::Update,

            model.rows.view.clone() {
                set_show_row_separators: true,
                set_reorderable: false,
                add_css_class: "data-table",
            },
        }
    }

    fn init(
        data: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let mut rows = TypedColumnView::new();
        rows.append_column::<SensorColumn>();
        rows.append_column::<CurrentColumn>();
        append_stats_columns(&mut rows);

        let model = Self { data, rows };

        let actions = gio::SimpleActionGroup::new();
        let menu = gio::Menu::new();

        for (id, name) in STATS_COLUMNS {
            let column = &model.rows.get_columns()[name];
            column.set_visible(CONFIG.read().stats_table_columns.contains(&id));

            actions.add_action(&gio::PropertyAction::new(name, column, "visible"));
            menu.append(
                column.title().as_deref(),
                Some(&format!("{ACTION_GROUP}.{name}")),
            );

            let sender = sender.clone();
            column.connect_visible_notify(move |_| sender.input(StatsTableMsg::ColumnsChanged));
        }

        for column in model.rows.get_columns().values() {
            column.set_header_menu(Some(&menu));
        }

        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>, root: &Self::Root) {
        if let StatsTableMsg::ColumnsChanged = msg {
            CONFIG
                .write()
                .edit(|config| config.stats_table_columns = self.visible_columns());
        }
        if root.is_mapped() {
            self.update_rows();
        }
    }
}

impl StatsTable {
    fn visible_columns(&self) -> Vec<StatsColumn> {
        STATS_COLUMNS
            .into_iter()
            .filter(|(_, name)| self.rows.get_columns()[name].is_visible())
            .map(|(id, _)| id)
            .collect()
    }

    fn update_rows(&mut self) {
        let data = self.data.read().unwrap();
        let stats = data.all_stats();

        let is_same_stats = self.rows.len() as usize == stats.len()
            && self
                .rows
                .iter()
                .zip(stats.keys())
                .all(|(row, stat)| row.borrow().stat == *stat);

        if !is_same_stats {
            self.rows.clear();
            self.rows
                .extend_from_iter(stats.keys().cloned().map(StatRow::new));
        }

        let visible_columns = self.visible_columns();
        for (row, points) in self.rows.iter().zip(stats.values()) {
            row.borrow()
                .update(points, data.last_timestamp(), &visible_columns);
        }
    }
}

struct StatRow {
    stat: StatType,
    current: StringBinding,
    values: HashMap<StatsColumn, StringBinding>,
}

impl StatRow {
    fn new(stat: StatType) -> Self {
        Self {
            stat,
            current: StringBinding::default(),
            values: STATS_COLUMNS
                .into_iter()
                .map(|(id, _)| (id, StringBinding::default()))
                .collect(),
        }
    }

    fn update(
        &self,
        points: StatSeriesRef<'_>,
        last_timestamp: Option<Timestamp>,
        visible_columns: &[StatsColumn],
    ) {
        let current = points
            .last()
            .filter(|(timestamp, _)| Some(*timestamp) == last_timestamp)
            .map(|(_, value)| *value);
        self.current.set(self.format(current));

        let mut values = points.iter().map(|(_, value)| *value).collect::<Vec<_>>();

        for column in visible_columns {
            self.values[column].set(self.format(column.calculate(&mut values)));
        }
    }

    fn format(&self, value: Option<f64>) -> String {
        value.map_or_else(
            || "–".to_owned(),
            |value| format!("{value:.0$}{1}", self.stat.precision(), self.stat.suffix()),
        )
    }
}

struct SensorColumn;

impl RelmColumn for SensorColumn {
    type Item = StatRow;
    type Root = gtk::Label;
    type Widgets = ();

    const COLUMN_NAME: &'static str = "sensor";
    const ENABLE_EXPAND: bool = true;

    fn header_title() -> String {
        fl!(I18N, "stats-sensor")
    }

    fn setup(_: &gtk::ListItem) -> (Self::Root, Self::Widgets) {
        let label = gtk::Label::builder().halign(gtk::Align::Start).build();

        (label, ())
    }

    fn bind(item: &mut Self::Item, _: &mut Self::Widgets, label: &mut Self::Root) {
        label.set_label(&item.stat.display());
    }
}

macro_rules! value_columns {
    ($(($struct:ident, $name:literal, $title:literal, $binding:expr),)*) => {
        $(
            struct $struct;

            impl RelmColumn for $struct {
                type Item = StatRow;
                type Root = gtk::Label;
                type Widgets = ();

                const COLUMN_NAME: &'static str = $name;

                fn header_title() -> String {
                    fl!(I18N, $title)
                }

                fn setup(_: &gtk::ListItem) -> (Self::Root, Self::Widgets) {
                    let label = gtk::Label::builder()
                        .halign(gtk::Align::Start)
                        .css_classes([css::NUMERIC])
                        .build();

                    (label, ())
                }

                fn bind(item: &mut Self::Item, _: &mut Self::Widgets, label: &mut Self::Root) {
                    let binding: fn(&StatRow) -> &StringBinding = $binding;
                    label.add_write_only_binding(binding(item), "label");
                }
            }
        )*
    };
}

macro_rules! stats_columns {
    ($(($struct:ident, $id:ident, $name:literal, $title:literal),)*) => {
        value_columns!($(($struct, $name, $title, |row| &row.values[&StatsColumn::$id]),)*);

        const STATS_COLUMNS: [(StatsColumn, &str); 7] = [$((StatsColumn::$id, $name),)*];

        fn append_stats_columns(rows: &mut TypedColumnView<StatRow, gtk::NoSelection>) {
            $(rows.append_column::<$struct>();)*
        }
    };
}

value_columns!((CurrentColumn, "current", "stats-current", |row| &row
    .current),);

stats_columns!(
    (MinimumColumn, Minimum, "minimum", "stats-minimum"),
    (AverageColumn, Average, "average", "stats-average"),
    (MedianColumn, Median, "median", "stats-median"),
    (MaximumColumn, Maximum, "maximum", "stats-maximum"),
    (Low10Column, Low10, "low-10", "stats-low-10"),
    (Low1Column, Low1, "low-1", "stats-low-1"),
    (Low01Column, Low01, "low-01", "stats-low-01"),
);
