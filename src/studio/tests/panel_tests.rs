//! Tests for how Studio draws its panels

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::style::Color;

use crate::studio::components::file_tree::{FileTreeState, render_file_tree};
use crate::studio::theme;

/// The colors of the top-left corner and of the title's first letter.
fn border_and_title(focused: bool) -> (Color, Color) {
    let mut terminal = Terminal::new(TestBackend::new(20, 4)).expect("terminal");
    let mut state = FileTreeState::new();
    terminal
        .draw(|frame| render_file_tree(frame, frame.area(), &mut state, "Files", focused))
        .expect("draws");
    let buffer = terminal.backend().buffer();
    assert_eq!(buffer[(2, 0)].symbol(), "F");
    (buffer[(0, 0)].fg, buffer[(2, 0)].fg)
}

#[test]
fn an_inactive_panel_keeps_its_title_readable() {
    let (border, title) = border_and_title(false);
    assert_eq!(border, theme::unfocused_border().fg.expect("border color"));
    assert_eq!(title, theme::text_muted_color());
}

#[test]
fn an_active_panel_lights_its_border_and_title_together() {
    let (border, title) = border_and_title(true);
    assert_eq!(border, theme::focused_border().fg.expect("border color"));
    assert_eq!(title, border);
}
