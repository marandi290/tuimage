use crossterm::cursor::{Hide, MoveTo};
use crossterm::execute;
use crossterm::style::Stylize;
use crossterm::terminal::{size as terminal_size, Clear, ClearType};
use std::error::Error;
use std::io::{self, Write};

/// Type-safe identifiers for every command in the Command Palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandId {
    ZoomIn,
    ZoomOut,
    ZoomFit,
    NextImage,
    PrevImage,
    FirstImage,
    LastImage,
    ToggleInvert,
    ToggleInfo,
    Quit,
}

pub struct PaletteCommand {
    pub id: CommandId,
    pub category: &'static str,
    pub key: &'static str,
    pub desc: &'static str,
}

pub const PALETTE_COMMANDS: &[PaletteCommand] = &[
    PaletteCommand {
        id: CommandId::ZoomIn,
        category: "View & Zoom",
        key: "+  /  =",
        desc: "Zoom In (+25%)",
    },
    PaletteCommand {
        id: CommandId::ZoomOut,
        category: "View & Zoom",
        key: "-",
        desc: "Zoom Out (-25%)",
    },
    PaletteCommand {
        id: CommandId::ZoomFit,
        category: "View & Zoom",
        key: "0  /  f",
        desc: "Reset Zoom to Fit (100%)",
    },
    PaletteCommand {
        id: CommandId::NextImage,
        category: "Gallery Navigation",
        key: "n / ] / Space",
        desc: "Next image in folder",
    },
    PaletteCommand {
        id: CommandId::PrevImage,
        category: "Gallery Navigation",
        key: "p / [",
        desc: "Previous image in folder",
    },
    PaletteCommand {
        id: CommandId::FirstImage,
        category: "Gallery Navigation",
        key: "g / Home",
        desc: "Jump to first image",
    },
    PaletteCommand {
        id: CommandId::LastImage,
        category: "Gallery Navigation",
        key: "G / End",
        desc: "Jump to last image",
    },
    PaletteCommand {
        id: CommandId::ToggleInvert,
        category: "Image Adjustments",
        key: "I (Shift+i)",
        desc: "Toggle Invert Colors (Negative)",
    },
    PaletteCommand {
        id: CommandId::ToggleInfo,
        category: "General",
        key: "i",
        desc: "Toggle Metadata Info HUD",
    },
    PaletteCommand {
        id: CommandId::Quit,
        category: "General",
        key: "q / Esc",
        desc: "Quit & Restore Terminal",
    },
];

enum PaletteRow {
    Category(&'static str),
    Command {
        index: usize,
        cmd: &'static PaletteCommand,
    },
}

/// Clears WezTerm's image layer and renders a centered Command Palette overlay with crossterm.
pub fn render_palette_overlay(selected_index: usize) -> Result<(), Box<dyn Error>> {
    let (term_cols, term_rows) = terminal_size()?;
    let box_width = term_cols.saturating_sub(4).clamp(48, 68);
    let inner_width = box_width.saturating_sub(2) as usize;
    let start_x = term_cols.saturating_sub(box_width) / 2;

    // Flatten categories and commands into renderable rows
    let mut rows = Vec::new();
    let mut last_category = "";
    let mut category_count: u16 = 0;
    for (index, cmd) in PALETTE_COMMANDS.iter().enumerate() {
        if cmd.category != last_category {
            last_category = cmd.category;
            category_count += 1;
            rows.push(PaletteRow::Category(cmd.category));
        }
        rows.push(PaletteRow::Command { index, cmd });
    }

    // Total box height = top border + title + dividers + rows + bottom border + footer hint
    let total_height = (rows.len() as u16) + category_count + 4;
    let start_y = term_rows.saturating_sub(total_height) / 2;

    let top_border = format!("┌{}┐", "─".repeat(inner_width));
    let divider = format!("├{}┤", "─".repeat(inner_width));
    let bottom_border = format!("└{}┘", "─".repeat(inner_width));

    let mut stdout = io::stdout().lock();
    execute!(stdout, Hide, Clear(ClearType::All))?;

    let mut row_y = start_y;

    // Top border
    execute!(stdout, MoveTo(start_x, row_y))?;
    write!(stdout, "{}", top_border.cyan())?;
    row_y += 1;

    // Centered modal title
    let title = "COMMAND PALETTE - SELECT & RUN [ENTER]";
    let pad_left = inner_width.saturating_sub(title.len()) / 2;
    let pad_right = inner_width.saturating_sub(title.len() + pad_left);
    execute!(stdout, MoveTo(start_x, row_y))?;
    write!(
        stdout,
        "{}{}{}{}{}",
        "│".cyan(),
        " ".repeat(pad_left),
        title.cyan().bold(),
        " ".repeat(pad_right),
        "│".cyan()
    )?;
    row_y += 1;

    // Divider + categories + commands (clipped safely if terminal is very short)
    let max_body_y = term_rows.saturating_sub(2);
    for entry in rows {
        if row_y >= max_body_y {
            break;
        }
        match entry {
            PaletteRow::Category(cat) => {
                execute!(stdout, MoveTo(start_x, row_y))?;
                write!(stdout, "{}", divider.as_str().dark_grey())?;
                row_y += 1;
                if row_y >= max_body_y {
                    break;
                }
                let label = format!(" {cat} ");
                let pad = inner_width.saturating_sub(label.len());
                execute!(stdout, MoveTo(start_x, row_y))?;
                write!(
                    stdout,
                    "{}{}{}{}",
                    "│".cyan(),
                    label.yellow().bold(),
                    " ".repeat(pad),
                    "│".cyan()
                )?;
                row_y += 1;
            }
            PaletteRow::Command { index, cmd } => {
                let is_selected = index == selected_index;
                let prefix = if is_selected { " ▶ " } else { "   " };
                let key_col = format!("{:<16}", cmd.key);
                let line_len = prefix.chars().count() + 16 + 2 + cmd.desc.len();
                let right_pad = inner_width.saturating_sub(line_len);

                execute!(stdout, MoveTo(start_x, row_y))?;
                if is_selected {
                    let full_row = format!("{prefix}{key_col}  {}{}", cmd.desc, " ".repeat(right_pad));
                    write!(
                        stdout,
                        "{}{}{}",
                        "│".cyan(),
                        full_row.black().on_cyan().bold(),
                        "│".cyan()
                    )?;
                } else {
                    write!(
                        stdout,
                        "{}{prefix}{}  {}{}{}",
                        "│".cyan(),
                        key_col.green().bold(),
                        cmd.desc.white(),
                        " ".repeat(right_pad),
                        "│".cyan()
                    )?;
                }
                row_y += 1;
            }
        }
    }

    // Bottom border
    if row_y < term_rows {
        execute!(stdout, MoveTo(start_x, row_y))?;
        write!(stdout, "{}", bottom_border.cyan())?;
        row_y += 1;
    }

    // Footer hint
    if row_y < term_rows {
        let hint = "[↑/↓] Navigate   [Enter] Execute   [Esc/Ctrl+P] Close";
        let hint_x = term_cols.saturating_sub(hint.chars().count() as u16) / 2;
        execute!(stdout, MoveTo(hint_x, row_y))?;
        write!(stdout, "{}", hint.dark_grey())?;
    }

    stdout.flush()?;
    Ok(())
}
