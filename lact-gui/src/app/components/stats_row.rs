use crate::app::components::info_row::{InfoRow, InfoRowExt};
use gtk::prelude::*;
use relm4::{
    ComponentParts, ComponentSender, FactorySender, css,
    factory::{DynamicIndex, FactoryComponent, FactoryVecDeque},
};

// Fixed line lengths keep the columns in place when the values change
const VALUES_PER_LINE: u32 = 4;
const DETAILS_PER_LINE: u32 = 2;

#[derive(Debug)]
pub struct Stat {
    pub name: String,
    pub value: String,
    pub warning: bool,
}

impl Stat {
    pub fn new(name: String, value: String) -> Self {
        Self {
            name,
            value,
            warning: false,
        }
    }
}

#[relm4::factory(pub)]
impl FactoryComponent for Stat {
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

#[derive(Debug, Default)]
pub struct Stats {
    /// Short values, displayed next to each other
    pub values: Vec<Stat>,
    /// Values of unpredictable length, displayed below on wider lines
    pub details: Vec<Stat>,
}

impl Stats {
    pub fn is_empty(&self) -> bool {
        self.values.is_empty() && self.details.is_empty()
    }
}

/// Live stats of a settings card, displayed as its first row.
pub struct StatsRow {
    values: FactoryVecDeque<Stat>,
    details: FactoryVecDeque<Stat>,
}

#[relm4::component(pub)]
impl relm4::SimpleComponent for StatsRow {
    type Init = ();
    type Input = Stats;
    type Output = ();

    view! {
        gtk::ListBoxRow {
            set_activatable: false,
            set_selectable: false,
            add_css_class: "stats-row",
            #[watch]
            set_visible: !model.values.is_empty() || !model.details.is_empty(),

            gtk::Box {
                set_orientation: gtk::Orientation::Vertical,
                set_spacing: 10,

                #[local_ref]
                values -> gtk::FlowBox {
                    set_column_spacing: 10,
                    set_row_spacing: 10,
                    set_homogeneous: true,
                    set_min_children_per_line: VALUES_PER_LINE,
                    set_max_children_per_line: VALUES_PER_LINE,
                    set_selection_mode: gtk::SelectionMode::None,
                    #[watch]
                    set_visible: !model.values.is_empty(),
                },

                #[local_ref]
                details -> gtk::FlowBox {
                    set_column_spacing: 10,
                    set_row_spacing: 10,
                    set_homogeneous: true,
                    #[watch]
                    set_min_children_per_line: model.details_per_line(),
                    #[watch]
                    set_max_children_per_line: model.details_per_line(),
                    set_selection_mode: gtk::SelectionMode::None,
                    #[watch]
                    set_visible: !model.details.is_empty(),
                },
            },
        }
    }

    fn init(
        _init: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = Self {
            values: FactoryVecDeque::builder().launch_default().detach(),
            details: FactoryVecDeque::builder().launch_default().detach(),
        };
        let values = model.values.widget();
        let details = model.details.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, stats: Self::Input, _sender: ComponentSender<Self>) {
        set_stats(&mut self.values, stats.values);
        set_stats(&mut self.details, stats.details);
    }
}

impl StatsRow {
    fn details_per_line(&self) -> u32 {
        if self.details.len() > 1 {
            DETAILS_PER_LINE
        } else {
            1
        }
    }
}

fn set_stats(items: &mut FactoryVecDeque<Stat>, stats: Vec<Stat>) {
    let mut items = items.guard();
    while items.len() > stats.len() {
        items.pop_back();
    }
    for (index, stat) in stats.into_iter().enumerate() {
        match items.get_mut(index) {
            Some(item) => *item = stat,
            None => {
                items.push_back(stat);
            }
        }
    }
}
