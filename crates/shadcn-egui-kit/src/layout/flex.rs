use egui::{Align, Direction, InnerResponse, Layout, Ui, vec2};

/// Arranges widgets in a row or column with egui's immediate-mode layout.
///
/// Wrapping follows the available width for rows and the available height for
/// columns. Alignment positions individual children within egui's allocated
/// slots. The closure runs once per call to `show`.
///
/// ```
/// use shadcn_egui_kit::{Button, egui::{Align, Ui}, layout::Flex};
///
/// fn actions(ui: &mut Ui) {
///     Flex::row().gap(12.0).wrap(true).align_cross(Align::Min).show(ui, |ui| {
///         ui.add(Button::new("Save"));
///         ui.add(Button::new("Cancel"));
///     });
/// }
/// ```
#[must_use]
#[derive(Debug, Clone, Copy)]
pub struct Flex {
    direction: Direction,
    gap: Option<f32>,
    wrap: bool,
    main_align: Align,
    cross_align: Align,
}

impl Flex {
    /// A left-to-right row with vertically centered items.
    pub fn row() -> Self {
        Self {
            direction: Direction::LeftToRight,
            gap: None,
            wrap: false,
            main_align: Align::Center,
            cross_align: Align::Center,
        }
    }

    /// A top-to-bottom column with left-aligned items.
    pub fn column() -> Self {
        Self {
            direction: Direction::TopDown,
            cross_align: Align::Min,
            ..Self::row()
        }
    }

    /// Sets the spacing between children and between wrapped lines in points.
    /// Defaults to the parent UI's item spacing.
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(if gap.is_finite() { gap.max(0.0) } else { 0.0 });
        self
    }

    /// Starts a new line when the next child exceeds the available space.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Aligns each child within its own slot along the direction of travel.
    pub fn align_main(mut self, align: Align) -> Self {
        self.main_align = align;
        self
    }

    /// Aligns children across the row (vertically) or column (horizontally).
    pub fn align_cross(mut self, align: Align) -> Self {
        self.cross_align = align;
        self
    }

    /// Creates the layout and returns the closure's result and container response.
    pub fn show<R>(self, ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let available = ui.available_size_before_wrap();
        let interact = ui.spacing().interact_size;
        let initial_size = match self.direction {
            Direction::LeftToRight => vec2(available.x, interact.y),
            _ if self.wrap => vec2(interact.x.min(available.x), available.y),
            _ => available,
        };
        let layout = Layout::from_main_dir_and_cross_align(self.direction, self.cross_align)
            .with_main_align(self.main_align)
            .with_main_wrap(self.wrap);

        let contents = |ui: &mut Ui| {
            if let Some(gap) = self.gap {
                ui.spacing_mut().item_spacing = vec2(gap, gap);
            }
            contents(ui)
        };
        if self.direction == Direction::TopDown && !self.wrap {
            ui.with_layout(layout, contents)
        } else {
            ui.allocate_ui_with_layout(initial_size, layout, contents)
        }
    }
}
