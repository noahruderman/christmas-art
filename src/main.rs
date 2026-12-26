use std::{
    f64::consts::PI,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Rect, Size},
    style::{Color, Style, Stylize},
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};

#[derive(Debug, Default)]
struct Snow {
    x: u16,
    y: u16,
    big: bool,
}

#[derive(Debug)]
pub struct App {
    exit: bool,
    snow: Vec<Snow>,
    size: Size,
    begin_time: Instant,
}

impl Default for App {
    fn default() -> App {
        App {
            exit: false,
            snow: vec![],
            size: Size::default(),
            begin_time: Instant::now(),
        }
    }
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        terminal.autoresize()?;
        let initial_size = terminal.size()?;
        self.on_resize(initial_size.width, initial_size.height);

        let tick_rate = Duration::from_millis(100);
        let mut last_tick = Instant::now();

        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if !event::poll(timeout)? {
                self.tick();
                last_tick = Instant::now();
                continue;
            }

            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) => self.handle_key_events(key_event),
            Event::Resize(cols, rows) => self.on_resize(cols, rows),
            _ => {}
        };
        Ok(())
    }

    fn handle_key_events(&mut self, key_event: KeyEvent) {
        if key_event.kind != KeyEventKind::Press {
            return;
        }

        match (key_event.modifiers, key_event.code) {
            (_, KeyCode::Esc | KeyCode::Char('q')) => self.exit(),
            (KeyModifiers::CONTROL, KeyCode::Char('c')) => self.exit(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn on_resize(&mut self, cols: u16, rows: u16) {
        if self.size.width > cols {
            self.snow.retain(|s| s.x < cols);
            self.size.width = cols;
        }
        if self.size.height > rows {
            self.snow.retain(|s| s.y < rows);
            self.size.height = rows;
        }

        let add_snow = |app: &mut App, x1: u16, y1: u16, x2: u16, y2: u16| {
            for y in y1..y2 {
                for x in x1..x2 {
                    if rand::random_ratio(1, 20) {
                        app.snow.push(Snow {
                            x,
                            y,
                            big: rand::random_bool(0.5),
                        });
                    }
                }
            }
        };

        if self.size.width < cols {
            add_snow(self, self.size.width, 0, cols, self.size.height);
            self.size.width = cols;
        }

        if self.size.height < rows {
            add_snow(self, 0, self.size.height, self.size.width, rows);
            self.size.height = rows;
        }
    }

    fn tick(&mut self) {
        const RATE: f64 = 0.15; // (0,1]

        for s in &mut self.snow {
            if rand::random_bool(RATE) {
                if s.big {
                    s.y += rand::random_range(0..=2);
                } else {
                    s.y += rand::random_range(0..=1);
                }
            }
        }

        for x in 0..self.size.width {
            if rand::random_bool(1.0 / 20.0 * RATE) {
                self.snow.push(Snow {
                    x,
                    y: 0,
                    big: rand::random_bool(0.5),
                });
            }
        }

        self.snow.retain(|s| s.y < self.size.height);
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let now = Instant::now();
        let elapsed_time = (now - self.begin_time).as_millis() as f64 / 1000.0;

        // period of light blink, in seconds
        const PERIOD: f64 = 3.0;

        buf.set_style(
            area,
            Style::default()
                .bg(Color::Rgb(0x10, 0x15, 0x30))
                .fg(Color::White),
        );
        let row_count = area.height as usize;
        let col_count = area.width as usize;

        for s in &self.snow {
            let ch = if s.big { '*' } else { '.' };
            if let Some(cell) = buf.cell_mut((s.x, s.y)) {
                cell.set_char(ch);
            }
        }

        let mut tree = (0..row_count / 2)
            .map(|row| {
                let line = vec!["*"; row * 2 + 1];
                Line::from(
                    line.iter()
                        .enumerate()
                        .map(|(col, cell)| {
                            let mut hasher = DefaultHasher::new();
                            (row, col).hash(&mut hasher);
                            let cell_hash = hasher.finish() % 256;

                            if row % 3 == 1 && col % 3 == 1 {
                                // sinusoidal brightness [0,1]
                                let brightness =
                                    (f64::sin((elapsed_time + cell_hash as f64) * PI / PERIOD)
                                        + 1.0)
                                        / 2.0;

                                // make lights a little more bright (>1 will be clamped)
                                let brightness = brightness + 0.15;

                                let intensity = (brightness * 255.0).round_ties_even() as u8;
                                let pulsing_yellow =
                                    Color::Rgb(intensity, intensity, intensity / 3);

                                cell.fg(pulsing_yellow)
                            } else if row % 3 != 1 && cell_hash % 16 == 4 {
                                let ornament_red = Color::Rgb(0x90, 0x30, 0x30);
                                "o".fg(ornament_red)
                            } else {
                                let tree_green = Color::Rgb(0x10, 0x77, 0x20);
                                cell.fg(tree_green)
                            }
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>();

        let trunk_height = row_count / 8 + 1;
        let trunk_width = row_count / 16 * 2 + 1;
        tree.append(
            &mut (0..trunk_height)
                .map(|_| {
                    "*".repeat(trunk_width)
                        .fg(Color::Rgb(0x55, 0x45, 0x45))
                        .into()
                })
                .collect::<Vec<_>>(),
        );

        let tree_offset = row_count / 8;
        // suspicious time complexity..
        for _ in 0..tree_offset {
            tree.insert(0, "".into());
        }

        if trunk_height >= 3 {
            let present1 = [
                Line::from(vec![
                    "  ".red().underlined(),
                    "ꝏ ".yellow(),
                    "  ".red().underlined(),
                ]),
                Line::from(vec!["| ".red(), "||".yellow(), " |".red()]),
                Line::from(vec!["|_".red(), "||".yellow(), "_|".red()]),
            ];

            let present2 = [
                Line::from(vec![
                    "  ".red().underlined(),
                    "∞".yellow(),
                    "  ".red().underlined(),
                ]),
                Line::from(vec!["|".red(), "_|_".yellow(), "|".red()]),
                Line::from(vec!["|_".red(), "|".yellow(), "_|".red()]),
            ];

            let present_bottom = tree_offset + row_count / 2 + trunk_height;

            // TODO: this if statement ensures present1.x >= 0, but we should handle this better
            // ie. move the present closer to the tree trunk if screen width is very narrow
            if col_count / 2 >= row_count / 4 + trunk_width {
                for i in 0..present1.len() {
                    buf.set_line(
                        (col_count / 2 - row_count / 4 - trunk_width) as u16,
                        (present_bottom + i - present1.len()) as u16,
                        &present1[i],
                        10,
                    );
                }

                for i in 0..present2.len() {
                    buf.set_line(
                        (col_count / 2 + row_count / 4 + trunk_width - present2[0].width()) as u16,
                        (present_bottom + i - present2.len()) as u16,
                        &present2[i],
                        10,
                    );
                }
            }
        }

        let tree_lines = Text::from(tree);

        let title = Line::from(" Merry Christmas! ".bold());
        let block = Block::new().title_bottom(title.centered());
        Paragraph::new(tree_lines)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}
