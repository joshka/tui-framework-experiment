use ratatui::layout::Flex;
use ratatui::prelude::*;
use std::fmt;

/// A widget that can be stored in a [`StackContainer`] and rendered repeatedly
///
/// This is implemented for every type `W` where `&W` implements [`Widget`], which includes all of
/// the built-in Ratatui widgets. To use a custom widget, implement [`Widget`] for a reference to it.
pub trait StackWidget {
    /// Draws the widget in the given area of the buffer without consuming it
    fn render_ref(&self, area: Rect, buf: &mut Buffer);
}

impl<W> StackWidget for W
where
    for<'a> &'a W: Widget,
{
    fn render_ref(&self, area: Rect, buf: &mut Buffer) {
        self.render(area, buf);
    }
}

/// A container that stacks widgets in a given direction
///
/// # Examples
///
/// ```rust
/// use ratatui::prelude::*;
/// use ratatui::widgets::*;
/// use tui_framework_experiment::StackContainer;
///
/// let mut stack = StackContainer::horizontal();
/// stack.push(Box::new(Paragraph::new("Left")), Constraint::Fill(1));
/// stack.push(Box::new(Paragraph::new("Center")), Constraint::Fill(2));
/// stack.push(Box::new(Paragraph::new("Right")), Constraint::Fill(1));
///
/// // or
///
/// let stack = StackContainer::horizontal().with_widgets(vec![
///     (Box::new(Paragraph::new("Left")), Constraint::Fill(1)),
///     (Box::new(Paragraph::new("Center")), Constraint::Fill(2)),
///     (Box::new(Paragraph::new("Right")), Constraint::Fill(1)),
/// ]);
/// ```
#[derive(Default)]
pub struct StackContainer {
    direction: Direction,
    flex: Flex,
    margin: u16,
    spacing: u16,
    widgets: Vec<(Box<dyn StackWidget>, Constraint)>,
}

impl fmt::Debug for StackContainer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StackContainer")
            .field("direction", &self.direction)
            .finish_non_exhaustive()
    }
}

impl StackContainer {
    pub fn new(direction: Direction) -> Self {
        Self {
            direction,
            ..Default::default()
        }
    }

    pub fn horizontal() -> Self {
        Self::new(Direction::Horizontal)
    }

    pub fn vertical() -> Self {
        Self::new(Direction::Vertical)
    }

    pub fn with_margin(mut self, margin: u16) -> Self {
        self.margin = margin;
        self
    }

    pub fn with_spacing(mut self, spacing: u16) -> Self {
        self.spacing = spacing;
        self
    }

    pub fn with_flex(mut self, flex: Flex) -> Self {
        self.flex = flex;
        self
    }

    pub fn with_widget(mut self, widget: Box<dyn StackWidget>, constraint: Constraint) -> Self {
        self.widgets.push((widget, constraint));
        self
    }

    pub fn with_widgets(mut self, widgets: Vec<(Box<dyn StackWidget>, Constraint)>) -> Self {
        self.widgets = widgets;
        self
    }

    pub fn push(&mut self, widget: Box<dyn StackWidget>, constraint: Constraint) {
        self.widgets.push((widget, constraint));
    }

    pub fn remove(&mut self, index: usize) {
        self.widgets.remove(index);
    }
}

impl Widget for &StackContainer {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::default()
            .direction(self.direction)
            .flex(self.flex)
            .margin(self.margin)
            .spacing(self.spacing)
            .constraints(self.widgets.iter().map(|(_, c)| *c));
        let areas = layout.split(area);
        let widgets = self.widgets.iter().map(|(w, _)| w);
        for (widget, area) in widgets.zip(areas.iter()) {
            widget.render_ref(*area, buf);
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::widgets::Paragraph;

    use super::*;

    #[test]
    fn renders_mixed_widgets_repeatedly() {
        let stack = StackContainer::vertical().with_widgets(vec![
            (Box::new(Line::raw("line")), Constraint::Length(1)),
            (Box::new(Paragraph::new("one\ntwo")), Constraint::Length(2)),
        ]);
        let area = Rect::new(0, 0, 4, 3);
        for _ in 0..2 {
            let mut buf = Buffer::empty(area);
            stack.render(area, &mut buf);
            assert_eq!(buf, Buffer::with_lines(["line", "one", "two"]));
        }
    }
}
