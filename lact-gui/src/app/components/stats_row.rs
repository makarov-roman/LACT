use crate::app::{
    components::info_row::{InfoRow, InfoRowExt},
    utils::ext::FlowBoxExt,
};
use adw::prelude::*;
use relm4::{
    ComponentParts, ComponentSender, FactorySender, RelmWidgetExt, css,
    factory::{DynamicIndex, FactoryComponent, FactoryVecDeque},
};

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

struct ExtraStat(Stat);

impl From<Stat> for ExtraStat {
    fn from(stat: Stat) -> Self {
        Self(stat)
    }
}

#[relm4::factory]
impl FactoryComponent for ExtraStat {
    type ParentWidget = gtk::ListBox;
    type Init = Stat;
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

#[derive(Debug, Default)]
pub struct StatsGroup {
    pub name: String,
    pub stats: Vec<Stat>,
}

#[derive(Debug, Default)]
pub struct Stats {
    pub values: Vec<Stat>,
    pub details: Vec<Stat>,
    pub extra: StatsGroup,
}

impl Stats {
    pub fn is_empty(&self) -> bool {
        self.values.is_empty() && self.details.is_empty() && self.extra.stats.is_empty()
    }
}

pub struct StatsRow {
    values: FactoryVecDeque<Stat>,
    details: FactoryVecDeque<Stat>,
    extra_name: String,
    extra: FactoryVecDeque<ExtraStat>,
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
            set_visible: !model.values.is_empty() || model.has_details(),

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
                    set_visible: model.has_details(),

                    append_child = &InfoRow {
                        #[watch]
                        set_name: model.extra_name.clone(),
                        #[watch]
                        set_value: model
                            .extra
                            .iter()
                            .map(|ExtraStat(stat)| format!("{}: {}", stat.name, stat.value))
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
        _init: Self::Init,
        root: Self::Root,
        _sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let model = Self {
            values: FactoryVecDeque::builder().launch_default().detach(),
            details: FactoryVecDeque::builder().launch_default().detach(),
            extra_name: String::new(),
            extra: FactoryVecDeque::builder().launch_default().detach(),
        };
        let values = model.values.widget();
        let details = model.details.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, stats: Self::Input, _sender: ComponentSender<Self>) {
        set_stats(&mut self.values, stats.values);
        set_stats(&mut self.details, stats.details);
        self.extra_name = stats.extra.name;
        set_stats(&mut self.extra, stats.extra.stats);
    }
}

impl StatsRow {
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

fn set_stats<T>(items: &mut FactoryVecDeque<T>, stats: Vec<Stat>)
where
    T: FactoryComponent<Init = Stat, Index = DynamicIndex> + From<Stat>,
{
    let mut items = items.guard();
    while items.len() > stats.len() {
        items.pop_back();
    }
    for (index, stat) in stats.into_iter().enumerate() {
        match items.get_mut(index) {
            Some(item) => *item = stat.into(),
            None => {
                items.push_back(stat);
            }
        }
    }
}
