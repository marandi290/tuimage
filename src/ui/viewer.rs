use crossterm::cursor::{MoveTo, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::style::Stylize;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, size as terminal_size, Clear, ClearType,
    EnterAlternateScreen, LeaveAlternateScreen,
};
use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::core::decoder::{get_image_metadata, ImageMetadata};
use crate::render::iterm::{render_iterm, RenderOptions, RenderedFrame};
use crate::ui::palette::{render_palette_overlay, CommandId, PALETTE_COMMANDS};

const PAN_STEP_X: u32 = 4;
const PAN_STEP_Y: u32 = 2;

/// RAII guard that enables raw mode + alternate screen on creation and guarantees
/// clean restoration when dropped (even on early return or error).
struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> Result<Self, Box<dyn Error>> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

struct ViewerState<'a> {
    images: &'a [PathBuf],
    current_index: usize,
    meta: ImageMetadata,
    file_name: String,
    zoom: f64,
    offset_x: u32,
    offset_y: u32,
    inverted: bool,
    show_info: bool,
    show_palette: bool,
    palette_index: usize,
    cached_key: String,
    cached_frame: Option<RenderedFrame>,
}

impl<'a> ViewerState<'a> {
    fn new(
        images: &'a [PathBuf],
        initial_index: usize,
        inverted: bool,
    ) -> Result<Self, Box<dyn Error>> {
        let current_index = initial_index.min(images.len().saturating_sub(1));
        let meta = get_image_metadata(&images[current_index])?;
        let file_name = Self::extract_name(&meta);

        Ok(Self {
            images,
            current_index,
            meta,
            file_name,
            zoom: 1.0,
            offset_x: 0,
            offset_y: 0,
            inverted,
            show_info: false,
            show_palette: false,
            palette_index: 0,
            cached_key: String::new(),
            cached_frame: None,
        })
    }

    fn extract_name(meta: &ImageMetadata) -> String {
        meta.file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image")
            .to_string()
    }

    fn switch_image(&mut self, new_index: usize) -> Result<(), Box<dyn Error>> {
        if new_index >= self.images.len() {
            return Ok(());
        }
        self.current_index = new_index;
        self.meta = get_image_metadata(&self.images[self.current_index])?;
        self.file_name = Self::extract_name(&self.meta);
        self.zoom = 1.0;
        self.offset_x = 0;
        self.offset_y = 0;
        self.cached_key.clear();
        self.cached_frame = None;
        self.render()
    }

    fn render(&mut self) -> Result<(), Box<dyn Error>> {
        if self.show_palette {
            return render_palette_overlay(self.palette_index);
        }

        let (cols_u16, rows_u16) = terminal_size()?;
        let term_cols = cols_u16.max(20) as u32;
        let term_rows = rows_u16.max(4) as u32;
        let available_rows = term_rows.saturating_sub(2).max(2);

        let frame_key = format!(
            "{}|{}|{}|{:.2}|{}|{}|{}",
            self.meta.file_path.display(),
            term_cols,
            available_rows,
            self.zoom,
            self.offset_x,
            self.offset_y,
            self.inverted
        );

        let frame = if frame_key == self.cached_key {
            if let Some(ref cached) = self.cached_frame {
                cached.clone()
            } else {
                unreachable!()
            }
        } else {
            let rendered = render_iterm(
                &self.meta,
                RenderOptions {
                    term_cols,
                    term_rows: available_rows,
                    zoom: self.zoom,
                    offset_x: self.offset_x,
                    offset_y: self.offset_y,
                    inverted: self.inverted,
                },
            )?;
            self.cached_key = frame_key;
            self.cached_frame = Some(rendered.clone());
            rendered
        };

        self.offset_x = frame.offset_x;
        self.offset_y = frame.offset_y;

        let zoom_pct = (self.zoom * 100.0).round() as u32;
        let badge = " tuimage ".black().on_cyan().bold();
        let gallery_counter = format!(" [{}/{}] ", self.current_index + 1, self.images.len())
            .white()
            .on_blue()
            .bold();
        let invert_badge = if self.inverted {
            format!("{} ", " INVERT ".black().on_yellow().bold())
        } else {
            String::new()
        };
        let file_label = format!(" {} ", self.file_name).white().bold();
        let zoom_label = format!(" {zoom_pct}% ").yellow();
        let pan_label = if frame.max_offset_x > 0 || frame.max_offset_y > 0 {
            format!(" [{},{}] ", self.offset_x, self.offset_y).cyan()
        } else {
            String::new().reset()
        };
        let help_label = "| [Ctrl+P] ".dark_grey();

        let status_row = if self.show_info {
            term_rows.saturating_sub(1).max(1)
        } else {
            term_rows
        };

        let mut stdout = io::stdout().lock();
        // Keep cursor visible (`Show`) because Windows ConPTY/WezTerm suppresses
        // OSC 1337 inline images while the cursor is hidden.
        execute!(stdout, Show, Clear(ClearType::All), MoveTo(0, 0))?;
        stdout.write_all(frame.sequence.as_bytes())?;
        execute!(stdout, MoveTo(0, (status_row - 1) as u16))?;
        write!(
            stdout,
            "{badge}{gallery_counter} {invert_badge}{file_label}{zoom_label}{pan_label}{help_label}"
        )?;

        if self.show_info {
            write!(
                stdout,
                "\r\n{}",
                format!(
                    " ℹ️  INFO: {} | {}×{}px | {:.1} KB | Screen: {}×{} ",
                    self.meta.file_path.display(),
                    self.meta.width,
                    self.meta.height,
                    self.meta.file_size as f64 / 1024.0,
                    term_cols,
                    term_rows
                )
                .white()
                .on_black()
            )?;
        }

        stdout.flush()?;
        Ok(())
    }

    /// Executes a palette command and returns `true` if the viewer should exit.
    fn execute_command(&mut self, id: CommandId) -> Result<bool, Box<dyn Error>> {
        match id {
            CommandId::ZoomIn => {
                self.zoom = ((self.zoom + 0.25) * 100.0).round() / 100.0;
                self.zoom = self.zoom.min(5.0);
                self.render()?;
            }
            CommandId::ZoomOut => {
                self.zoom = ((self.zoom - 0.25) * 100.0).round() / 100.0;
                self.zoom = self.zoom.max(0.5);
                if self.zoom <= 1.0 {
                    self.offset_x = 0;
                    self.offset_y = 0;
                }
                self.render()?;
            }
            CommandId::ZoomFit => {
                self.zoom = 1.0;
                self.offset_x = 0;
                self.offset_y = 0;
                self.render()?;
            }
            CommandId::NextImage => {
                let next = (self.current_index + 1) % self.images.len();
                self.switch_image(next)?;
            }
            CommandId::PrevImage => {
                let prev = (self.current_index + self.images.len() - 1) % self.images.len();
                self.switch_image(prev)?;
            }
            CommandId::FirstImage => {
                self.switch_image(0)?;
            }
            CommandId::LastImage => {
                self.switch_image(self.images.len() - 1)?;
            }
            CommandId::ToggleInvert => {
                self.inverted = !self.inverted;
                self.render()?;
            }
            CommandId::ToggleInfo => {
                self.show_info = !self.show_info;
                self.render()?;
            }
            CommandId::Quit => return Ok(true),
        }
        Ok(false)
    }
}

/// Runs the interactive full-screen gallery viewer loop.
pub fn start_viewer(
    images: &[PathBuf],
    initial_index: usize,
    initial_invert: bool,
) -> Result<(), Box<dyn Error>> {
    if images.is_empty() {
        return Err("No images to view.".into());
    }

    let _guard = TerminalGuard::enter()?;
    let mut state = ViewerState::new(images, initial_index, initial_invert)?;
    state.render()?;

    loop {
        match event::read()? {
            Event::Resize(_, _) => {
                state.render()?;
            }
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                let is_ctrl_c =
                    key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL);
                if is_ctrl_c {
                    break;
                }

                // Toggle Command Palette with Ctrl+P or '?'
                let is_palette_toggle = (key.code == KeyCode::Char('p')
                    && key.modifiers.contains(KeyModifiers::CONTROL))
                    || key.code == KeyCode::Char('?');
                if is_palette_toggle {
                    state.show_palette = !state.show_palette;
                    state.render()?;
                    continue;
                }

                // Handle keys while Command Palette is open
                if state.show_palette {
                    match key.code {
                        KeyCode::Down | KeyCode::Char('j') => {
                            state.palette_index = (state.palette_index + 1) % PALETTE_COMMANDS.len();
                            state.render()?;
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            state.palette_index = (state.palette_index + PALETTE_COMMANDS.len() - 1)
                                % PALETTE_COMMANDS.len();
                            state.render()?;
                        }
                        KeyCode::Enter => {
                            state.show_palette = false;
                            let cmd_id = PALETTE_COMMANDS[state.palette_index].id;
                            if state.execute_command(cmd_id)? {
                                break;
                            }
                        }
                        KeyCode::Esc | KeyCode::Char('q') => {
                            state.show_palette = false;
                            state.render()?;
                        }
                        _ => {}
                    }
                    continue;
                }

                // Standard viewer keybindings
                if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
                    break;
                }

                match key.code {
                    KeyCode::Char('n') | KeyCode::Char(']') | KeyCode::Char(' ') => {
                        state.execute_command(CommandId::NextImage)?;
                    }
                    KeyCode::Char('p') | KeyCode::Char('[') => {
                        state.execute_command(CommandId::PrevImage)?;
                    }
                    KeyCode::Char('g') | KeyCode::Home => {
                        state.execute_command(CommandId::FirstImage)?;
                    }
                    KeyCode::Char('G') | KeyCode::End => {
                        state.execute_command(CommandId::LastImage)?;
                    }
                    KeyCode::Char('+') | KeyCode::Char('=') => {
                        state.execute_command(CommandId::ZoomIn)?;
                    }
                    KeyCode::Char('-') => {
                        state.execute_command(CommandId::ZoomOut)?;
                    }
                    KeyCode::Char('0') | KeyCode::Char('f') => {
                        state.execute_command(CommandId::ZoomFit)?;
                    }
                    KeyCode::Right | KeyCode::Char('l') => {
                        state.offset_x = state.offset_x.saturating_add(PAN_STEP_X);
                        state.render()?;
                    }
                    KeyCode::Left | KeyCode::Char('h') => {
                        state.offset_x = state.offset_x.saturating_sub(PAN_STEP_X);
                        state.render()?;
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        state.offset_y = state.offset_y.saturating_add(PAN_STEP_Y);
                        state.render()?;
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        state.offset_y = state.offset_y.saturating_sub(PAN_STEP_Y);
                        state.render()?;
                    }
                    KeyCode::Char('I') => {
                        state.execute_command(CommandId::ToggleInvert)?;
                    }
                    KeyCode::Char('i') => {
                        state.execute_command(CommandId::ToggleInfo)?;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    Ok(())
}
