use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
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

#[derive(Debug, Default)]
pub struct App {
    exit: bool,
    snow: Vec<Snow>,
    size: Size,
}

pub struct Tree {}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        terminal.autoresize()?;
        self.size = terminal.size()?;
        self.init_snow();

        let tick_rate = Duration::from_millis(100);
        let mut last_tick = Instant::now();

        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if !event::poll(timeout)? {
                self.size = terminal.size()?;
                self.tick();
                last_tick = Instant::now();
                continue;
            }

            self.handle_events()?;
        }
        Ok(())
    }

    fn init_snow(&mut self) {
        for y in 0..self.size.height {
            for x in 0..self.size.width {
                if rand::random_ratio(1, 20) {
                    self.snow.push(Snow {
                        x,
                        y,
                        big: rand::random_bool(0.5),
                    });
                }
            }
        }
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_events(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_events(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Char('t') => self.tick(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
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
            .map(|r| {
                let line = vec!["*"; r * 2 + 1];
                Line::from(
                    line.iter()
                        .enumerate()
                        .map(|(c, x)| {
                            if r % 3 == 1 && c % 3 == 1 {
                                if rand::random() {
                                    x.yellow().bg(Color::Rgb(0x20, 0x20, 0x05)).bold()
                                } else {
                                    x.yellow()
                                }
                            } else {
                                let tree_green = Color::Rgb(0x10, 0x77, 0x20);
                                x.fg(tree_green)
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

        if trunk_height >= 3 {
            let present = vec![
                Line::from(vec![
                    "  ".red().underlined(),
                    "ꝏ ".yellow(),
                    "  ".red().underlined(),
                ]),
                Line::from(vec!["| ".red(), "||".yellow(), " |".red()]),
                Line::from(vec!["|_".red(), "||".yellow(), "_|".red()]),
            ];

            let present2 = vec![
                Line::from(vec![
                    "  ".red().underlined(),
                    "∞".yellow(),
                    "  ".red().underlined(),
                ]),
                Line::from(vec!["|".red(), "_|_".yellow(), "|".red()]),
                Line::from(vec!["|_".red(), "|".yellow(), "_|".red()]),
            ];

            let present_bottom = row_count / 2 + trunk_height;

            for i in 0..present.len() {
                buf.set_line(
                    (col_count / 2 - row_count / 4 - trunk_width) as u16,
                    (present_bottom + i - present.len()) as u16,
                    &present[i],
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
