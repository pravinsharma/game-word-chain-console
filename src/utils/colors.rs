//! Color palette for link visualization

use ratatui::style::Color;

/// 16 distinct colors for chain links
pub const LINK_COLORS: [Color; 16] = [
    Color::Red,                // 0 - Bright Red
    Color::Green,              // 1 - Bright Green
    Color::Yellow,             // 2 - Bright Yellow
    Color::Blue,               // 3 - Bright Blue
    Color::Magenta,            // 4 - Bright Magenta
    Color::Cyan,               // 5 - Bright Cyan
    Color::White,              // 6 - Bright White
    Color::Rgb(255, 165, 0),   // 7 - Orange
    Color::Rgb(0, 255, 0),     // 8 - Lime
    Color::Rgb(255, 192, 203), // 9 - Pink
    Color::Rgb(0, 255, 255),   // 10 - Turquoise
    Color::Rgb(238, 130, 238), // 11 - Violet
    Color::Rgb(255, 215, 0),   // 12 - Gold
    Color::Rgb(255, 127, 80),  // 13 - Coral
    Color::Rgb(135, 206, 235), // 14 - Sky Blue
    Color::Rgb(221, 160, 221), // 15 - Plum
];

/// Colorblind-friendly palette (deuteranopia/protanopia safe)
pub const COLORBLIND_COLORS: [Color; 16] = [
    Color::Rgb(0, 0, 255),     // Blue
    Color::Rgb(255, 165, 0),   // Orange
    Color::Rgb(255, 255, 0),   // Yellow
    Color::Rgb(0, 255, 255),   // Cyan
    Color::Rgb(255, 0, 255),   // Magenta
    Color::Rgb(255, 255, 255), // White
    Color::Rgb(128, 0, 128),   // Purple
    Color::Rgb(0, 128, 128),   // Teal
    Color::Rgb(255, 192, 203), // Pink
    Color::Rgb(165, 42, 42),   // Brown
    Color::Rgb(128, 128, 0),   // Olive
    Color::Rgb(0, 0, 128),     // Navy
    Color::Rgb(128, 0, 0),     // Maroon
    Color::Rgb(0, 128, 0),     // Green (dark)
    Color::Rgb(128, 128, 128), // Gray
    Color::Rgb(0, 0, 0),       // Black
];

/// High contrast colors
pub const HIGH_CONTRAST_COLORS: [Color; 16] = [
    Color::White,
    Color::Yellow,
    Color::Cyan,
    Color::Green,
    Color::Magenta,
    Color::Red,
    Color::Blue,
    Color::Rgb(255, 165, 0),
    Color::Rgb(255, 255, 255),
    Color::Rgb(255, 192, 203),
    Color::Rgb(0, 255, 255),
    Color::Rgb(238, 130, 238),
    Color::Rgb(255, 215, 0),
    Color::Rgb(255, 127, 80),
    Color::Rgb(135, 206, 235),
    Color::Rgb(221, 160, 221),
];

pub fn link_color_style(index: usize) -> ratatui::style::Style {
    let color = LINK_COLORS[index % 16];
    ratatui::style::Style::default().fg(color).bg(Color::Reset)
}

pub fn link_color_style_colorblind(index: usize) -> ratatui::style::Style {
    let color = COLORBLIND_COLORS[index % 16];
    ratatui::style::Style::default().fg(color).bg(Color::Reset)
}

pub fn link_color_style_high_contrast(index: usize) -> ratatui::style::Style {
    let color = HIGH_CONTRAST_COLORS[index % 16];
    ratatui::style::Style::default().fg(color).bg(Color::Reset)
}
