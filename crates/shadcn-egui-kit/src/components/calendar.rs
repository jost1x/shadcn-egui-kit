use std::{collections::BTreeSet, ops::RangeInclusive};

use chrono::{Datelike, Days, Months};
pub use chrono::{NaiveDate as CalendarDate, Weekday};
use egui::{
    Align, Align2, Color32, CornerRadius, Direction, FontId, Key, Layout, Modifiers, Rect,
    Response, Role, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, vec2,
};

use crate::{
    Theme, ThemeTokens,
    theme::typography::{BODY_SIZE, medium_font},
};

use super::{Button, Icon, Select, appearance::surface};

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const SHORT_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
const WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

/// Inclusive date range. An absent end means the user has picked the first day only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarRange {
    start: CalendarDate,
    end: Option<CalendarDate>,
}

impl CalendarRange {
    pub fn from_start(start: CalendarDate) -> Self {
        Self { start, end: None }
    }

    pub fn new(start: CalendarDate, end: CalendarDate) -> Self {
        Self {
            start: start.min(end),
            end: Some(start.max(end)),
        }
    }

    pub fn start(self) -> CalendarDate {
        self.start
    }

    pub fn end(self) -> Option<CalendarDate> {
        self.end
    }
}

enum Selection<'a> {
    Single(&'a mut Option<CalendarDate>),
    Multiple(&'a mut BTreeSet<CalendarDate>),
    Range(&'a mut Option<CalendarRange>),
}

/// Gregorian calendar with caller-owned month and selection.
/// The date passed as the month can be any day in it. Month navigation writes its first day.
pub struct Calendar<'a> {
    month: &'a mut CalendarDate,
    selection: Selection<'a>,
    today: Option<CalendarDate>,
    disabled: Option<&'a dyn Fn(CalendarDate) -> bool>,
    years: Option<RangeInclusive<i32>>,
    week_start: Weekday,
    outside_days: bool,
    week_numbers: bool,
    cell_size: f32,
}

impl<'a> Calendar<'a> {
    pub fn new(month: &'a mut CalendarDate, selected: &'a mut Option<CalendarDate>) -> Self {
        Self::with_selection(month, Selection::Single(selected))
    }

    pub fn multiple(month: &'a mut CalendarDate, selected: &'a mut BTreeSet<CalendarDate>) -> Self {
        Self::with_selection(month, Selection::Multiple(selected))
    }

    pub fn range(month: &'a mut CalendarDate, selected: &'a mut Option<CalendarRange>) -> Self {
        Self::with_selection(month, Selection::Range(selected))
    }

    fn with_selection(month: &'a mut CalendarDate, selection: Selection<'a>) -> Self {
        Self {
            month,
            selection,
            today: None,
            disabled: None,
            years: None,
            week_start: Weekday::Sun,
            outside_days: true,
            week_numbers: false,
            cell_size: 32.0,
        }
    }

    /// Highlight the caller's local date.
    pub fn today(mut self, today: CalendarDate) -> Self {
        self.today = Some(today);
        self
    }

    /// Days matching the predicate cannot be activated.
    pub fn disabled(mut self, predicate: &'a dyn Fn(CalendarDate) -> bool) -> Self {
        self.disabled = Some(predicate);
        self
    }

    /// Show compact month and year dropdowns and restrict navigation to these years.
    pub fn month_year_dropdown(mut self, years: RangeInclusive<i32>) -> Self {
        let start = (*years.start()).max(CalendarDate::MIN.year());
        let end = (*years.end()).min(CalendarDate::MAX.year());
        self.years = (start <= end).then_some(start..=end);
        self
    }

    pub fn week_starts_on(mut self, day: Weekday) -> Self {
        self.week_start = day;
        self
    }

    pub fn show_outside_days(mut self, show: bool) -> Self {
        self.outside_days = show;
        self
    }

    /// Show ISO week numbers.
    pub fn show_week_numbers(mut self, show: bool) -> Self {
        self.week_numbers = show;
        self
    }

    pub fn cell_size(mut self, points: f32) -> Self {
        self.cell_size = points.max(24.0);
        self
    }

    fn available(&self, day: CalendarDate) -> bool {
        self.years
            .as_ref()
            .is_none_or(|years| years.contains(&day.year()))
            && !self.disabled.is_some_and(|disabled| disabled(day))
    }

    fn select(&mut self, day: CalendarDate) {
        match &mut self.selection {
            Selection::Single(value) => {
                **value = (**value != Some(day)).then_some(day);
            }
            Selection::Multiple(values) => {
                if !values.remove(&day) {
                    values.insert(day);
                }
            }
            Selection::Range(value) => {
                let range = match **value {
                    Some(range) if range.end.is_none() => CalendarRange::new(range.start, day),
                    _ => CalendarRange::from_start(day),
                };
                **value = Some(range);
            }
        }
    }

    fn day_style(&self, day: CalendarDate) -> DayStyle {
        match &self.selection {
            Selection::Single(selected) if **selected == Some(day) => DayStyle::Selected,
            Selection::Multiple(selected) if selected.contains(&day) => DayStyle::Selected,
            Selection::Range(selected) => match **selected {
                Some(range) if range.start == day => {
                    if range.end.is_some_and(|end| end > day) {
                        DayStyle::Start
                    } else {
                        DayStyle::Selected
                    }
                }
                Some(range) if range.end == Some(day) => DayStyle::End,
                Some(range) if range.start < day && range.end.is_some_and(|end| day < end) => {
                    DayStyle::Middle
                }
                _ => DayStyle::Normal,
            },
            _ => DayStyle::Normal,
        }
    }

    fn show(&mut self, ui: &mut Ui, theme: &Theme) -> bool {
        let tokens = theme.tokens(ui.ctx());
        let columns = if self.week_numbers { 8.0 } else { 7.0 };
        let cell = self.cell_size.min(ui.available_width() / columns).max(20.0);
        let width = cell * columns;
        let focus_id = ui.unique_id().with("calendar-focused-day");
        let day_id = |day| focus_id.with(day);
        let mut month = first_of_month(*self.month);
        if let Some(years) = &self.years {
            let year = month.year().clamp(*years.start(), *years.end());
            month = month.with_year(year).unwrap_or(month);
        }
        let cached = ui
            .ctx()
            .data(|data| data.get_temp::<CalendarDate>(focus_id));
        let mut focus_request = None;
        if let Some(day) = cached.filter(|day| ui.memory(|memory| memory.has_focus(day_id(*day))))
            && self.available(day)
            && ui.is_enabled()
            && let Some(movement) = Movement::from_input(ui)
        {
            ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
            if let Some(next) = movement.destination(self, day) {
                month = first_of_month(next);
                focus_request = Some(next);
            }
        }
        month = self.caption(ui, month, width);
        *self.month = month;

        let offset = week_offset(month, self.week_start);
        let days = u32::from(month.num_days_in_month());
        let rows = (offset + days).div_ceil(7);
        let dates_in_month = || (0..days).filter_map(|i| offset_date(month, i as i32));
        let tab_day = focus_request
            .or(cached.filter(|day| first_of_month(*day) == month && self.available(*day)))
            .or_else(|| {
                dates_in_month()
                    .find(|day| self.available(*day) && self.day_style(*day).is_endpoint())
            })
            .or(self
                .today
                .filter(|day| first_of_month(*day) == month && self.available(*day)))
            .or_else(|| dates_in_month().find(|day| self.available(*day)));
        let (head, _) = ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
        let painter = ui.painter().clone();
        let heading = |rect: Rect, label: &str| {
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(12.0),
                tokens.muted_foreground,
            );
        };
        let inset = if self.week_numbers { cell } else { 0.0 };
        for col in 0..7 {
            let weekday = (col + self.week_start.num_days_from_sunday() as usize) % 7;
            heading(cell_rect(head, inset, cell, col), WEEKDAYS[weekday]);
        }

        let mut changed = false;
        let mut roving = tab_day;
        for row in 0..rows {
            let (rect, _) = ui.allocate_exact_size(vec2(width, cell), Sense::hover());
            let start = (row * 7) as i32 - offset as i32;
            if self.week_numbers {
                let thursday = Weekday::Thu.days_since(self.week_start) as i32;
                if let Some(day) = offset_date(month, start + thursday) {
                    heading(
                        cell_rect(rect, 0.0, cell, 0),
                        &format!("{:02}", day.iso_week().week()),
                    );
                }
            }
            for col in 0..7 {
                let Some(day) = offset_date(month, start + col as i32) else {
                    continue;
                };
                let outside = first_of_month(day) != month;
                if outside && !self.outside_days {
                    continue;
                }
                let rect = cell_rect(rect, inset, cell, col);
                let enabled = self.available(day) && ui.is_enabled();
                let sense = if !enabled {
                    Sense::hover()
                } else if Some(day) == tab_day {
                    Sense::click()
                } else {
                    Sense::CLICK
                };
                let response = ui.interact(rect, day_id(day), sense);
                if focus_request == Some(day) {
                    response.request_focus();
                }
                response.widget_info(|| {
                    let name = day.format("%A, %B %-d, %Y").to_string();
                    WidgetInfo::selected(
                        Role::Button,
                        enabled,
                        self.day_style(day) != DayStyle::Normal,
                        name,
                    )
                });
                if enabled && response.clicked() {
                    self.select(day);
                    changed = true;
                    *self.month = first_of_month(day);
                    response.request_focus();
                    roving = Some(day);
                }
                let style = self.day_style(day);
                style.paint(DayCell {
                    ui,
                    rect,
                    response: &response,
                    theme,
                    tokens,
                    day,
                    outside,
                    enabled,
                    today: self.today == Some(day),
                    first_column: col == 0 || (!self.outside_days && day.day() == 1),
                    last_column: col == 6 || (!self.outside_days && day.day() == days),
                });
            }
        }
        if let Some(day) = roving {
            ui.ctx().data_mut(|data| data.insert_temp(focus_id, day));
        }
        changed
    }

    fn caption(&self, ui: &mut Ui, month: CalendarDate, width: f32) -> CalendarDate {
        let adjacent = |next: Option<CalendarDate>| {
            next.filter(|day| {
                self.years
                    .as_ref()
                    .is_none_or(|years| years.contains(&day.year()))
            })
        };
        let previous = adjacent(month.checked_sub_months(Months::new(1)));
        let next = adjacent(month.checked_add_months(Months::new(1)));
        let mut visible = month;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if ui
                .add_enabled(
                    previous.is_some(),
                    Button::icon("Previous month", Icon::ChevronLeft),
                )
                .clicked()
                && let Some(previous) = previous
            {
                visible = previous;
            }
            let caption_width = width - 64.0;
            ui.allocate_ui_with_layout(
                vec2(caption_width, 32.0),
                Layout::centered_and_justified(Direction::LeftToRight),
                |ui| {
                    ui.set_min_width(caption_width);
                    if let Some(years) = &self.years {
                        visible =
                            dropdown_caption(ui, month, years, caption_width).unwrap_or(visible);
                    } else {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!(
                                    "{} {}",
                                    MONTHS[month.month0() as usize],
                                    month.year()
                                ))
                                .font(medium_font(ui, BODY_SIZE)),
                            )
                            .truncate(),
                        );
                    }
                },
            );
            if ui
                .add_enabled(
                    next.is_some(),
                    Button::icon("Next month", Icon::ChevronRight),
                )
                .clicked()
                && let Some(next) = next
            {
                visible = next;
            }
        });
        visible
    }
}

impl Widget for Calendar<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let tokens = theme.tokens(ui.ctx());
        let content = surface(&theme, tokens.background, tokens.border)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    self.show(ui, &theme)
                })
                .inner
            });
        let mut response = content.response;
        if content.inner {
            response.mark_changed();
            ui.ctx().request_repaint();
        }
        response
    }
}

fn dropdown_caption(
    ui: &mut Ui,
    month: CalendarDate,
    years: &RangeInclusive<i32>,
    width: f32,
) -> Option<CalendarDate> {
    let labels: Vec<_> = years.clone().map(|year| year.to_string()).collect();
    let labels: Vec<_> = labels.iter().map(String::as_str).collect();
    let mut month_index = month.month0() as usize;
    let mut year_index = (month.year() - *years.start()) as usize;
    let month_width = ((width - 4.0) / 2.0).clamp(40.0, 78.0);
    let year_width = month_width;
    let controls_width = month_width + year_width + 4.0;
    let mut changed = false;
    ui.allocate_ui_with_layout(
        vec2(width, 32.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(((width - controls_width) / 2.0).max(0.0));
            let month =
                ui.add(Select::unlabelled(&mut month_index, &SHORT_MONTHS).width(month_width));
            ui.add_space(4.0);
            let year = ui.add(Select::unlabelled(&mut year_index, &labels).width(year_width));
            ui.ctx()
                .accesskit_node_builder(month.id, |node| node.set_label("Month"));
            ui.ctx()
                .accesskit_node_builder(year.id, |node| node.set_label("Year"));
            changed = month.changed() || year.changed();
        },
    );
    changed
        .then(|| {
            CalendarDate::from_ymd_opt(
                *years.start() + year_index as i32,
                month_index as u32 + 1,
                1,
            )
        })
        .flatten()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DayStyle {
    Normal,
    Selected,
    Start,
    Middle,
    End,
}

struct DayCell<'a> {
    ui: &'a Ui,
    rect: Rect,
    response: &'a Response,
    theme: &'a Theme,
    tokens: &'a ThemeTokens,
    day: CalendarDate,
    outside: bool,
    enabled: bool,
    today: bool,
    first_column: bool,
    last_column: bool,
}

impl DayStyle {
    fn is_endpoint(self) -> bool {
        matches!(self, Self::Selected | Self::Start | Self::End)
    }

    fn paint(self, cell: DayCell<'_>) {
        let DayCell {
            ui,
            rect,
            response,
            theme,
            tokens: t,
            day,
            outside,
            enabled,
            today,
            first_column,
            last_column,
        } = cell;
        let painter = ui.painter();
        let radius = theme.radius();
        let range_rect = match self {
            Self::Start if !last_column => {
                Some(Rect::from_min_max(rect.center_top(), rect.right_bottom()))
            }
            Self::End if !first_column => {
                Some(Rect::from_min_max(rect.left_top(), rect.center_bottom()))
            }
            Self::Middle => Some(rect),
            _ => None,
        };
        if let Some(range_rect) = range_rect {
            let round_left = first_column && self != Self::Start;
            let round_right = last_column && self != Self::End;
            let band_radius = CornerRadius {
                nw: if round_left { radius.nw } else { 0 },
                sw: if round_left { radius.sw } else { 0 },
                ne: if round_right { radius.ne } else { 0 },
                se: if round_right { radius.se } else { 0 },
            };
            painter.rect_filled(range_rect, band_radius, t.accent);
        }
        let (fill, mut text) = if self.is_endpoint() {
            (t.primary, t.primary_foreground)
        } else if (response.hovered() && enabled) || (today && !outside) {
            (t.accent, t.accent_foreground)
        } else if self == Self::Middle {
            (Color32::TRANSPARENT, t.accent_foreground)
        } else {
            (Color32::TRANSPARENT, t.foreground)
        };
        if !enabled || (outside && !self.is_endpoint() && self != Self::Middle) {
            text = if !enabled {
                text.gamma_multiply(0.5)
            } else {
                t.muted_foreground
            };
        }
        if fill != Color32::TRANSPARENT {
            painter.rect_filled(rect, radius, fill);
        }
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            day.day(),
            FontId::proportional(BODY_SIZE),
            text,
        );
        if response.has_focus() {
            painter.rect_stroke(
                rect.shrink(1.0),
                radius,
                Stroke::new(1.5, t.ring),
                StrokeKind::Inside,
            );
        }
    }
}

#[derive(Clone, Copy)]
enum Movement {
    Days(i32),
    WeekEdge { end: bool },
    Months(i32),
}

impl Movement {
    fn from_input(ui: &Ui) -> Option<Self> {
        ui.input_mut(|input| {
            for (key, movement) in [
                (Key::ArrowLeft, Self::Days(-1)),
                (Key::ArrowRight, Self::Days(1)),
                (Key::ArrowUp, Self::Days(-7)),
                (Key::ArrowDown, Self::Days(7)),
                (Key::Home, Self::WeekEdge { end: false }),
                (Key::End, Self::WeekEdge { end: true }),
                (Key::PageUp, Self::Months(-1)),
                (Key::PageDown, Self::Months(1)),
            ] {
                if let Self::Months(months) = movement
                    && input.consume_key(Modifiers::SHIFT, key)
                {
                    return Some(Self::Months(months * 12));
                }
                if input.consume_key(Modifiers::NONE, key) {
                    return Some(movement);
                }
            }
            None
        })
    }

    fn destination(self, calendar: &Calendar<'_>, from: CalendarDate) -> Option<CalendarDate> {
        let (target, step, attempts) = match self {
            Self::Days(step) => (offset_date(from, step)?, step, 366 / step.unsigned_abs()),
            Self::WeekEdge { end } => {
                let before = week_offset(from, calendar.week_start) as i32;
                let delta = if end { 6 - before } else { -before };
                (
                    offset_date(from, delta)?,
                    if end { -1 } else { 1 },
                    delta.unsigned_abs() + 1,
                )
            }
            Self::Months(months) => {
                let distance = Months::new(months.unsigned_abs());
                let target = if months < 0 {
                    from.checked_sub_months(distance)?
                } else {
                    from.checked_add_months(distance)?
                };
                let month = first_of_month(target);
                return (0..month.num_days_in_month())
                    .filter_map(|i| offset_date(month, i as i32))
                    .filter(|day| calendar.available(*day))
                    .min_by_key(|day| day.day().abs_diff(target.day()));
            }
        };
        (0..attempts)
            .filter_map(|i| offset_date(target, i as i32 * step))
            .find(|day| calendar.available(*day))
    }
}

fn first_of_month(day: CalendarDate) -> CalendarDate {
    day.with_day(1)
        .expect("the first day of a valid month exists")
}

fn offset_date(day: CalendarDate, offset: i32) -> Option<CalendarDate> {
    let days = Days::new(u64::from(offset.unsigned_abs()));
    if offset < 0 {
        day.checked_sub_days(days)
    } else {
        day.checked_add_days(days)
    }
}

fn week_offset(day: CalendarDate, start: Weekday) -> u32 {
    day.weekday().days_since(start)
}

fn cell_rect(row: Rect, inset: f32, size: f32, column: usize) -> Rect {
    Rect::from_min_size(
        row.left_top() + vec2(inset + size * column as f32, 0.0),
        vec2(size, row.height()),
    )
}
