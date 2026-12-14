use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::{Color, Stylize},
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};

#[derive(Debug, Default)]
struct Snow {
    x: usize,
    y: usize,
    big: bool,
}

#[derive(Debug, Default)]
pub struct App {
    exit: bool,
    snow: Vec<Snow>,
}

pub struct Tree {}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        terminal.autoresize()?;
        self.init_snow(terminal.get_frame().area());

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

    fn init_snow(&mut self, area: Rect) {
        let row_count = area.height as usize;
        let col_count = area.width as usize;
        for y in 0..row_count {
            for x in 0..col_count {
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
        for s in &mut self.snow {
            if s.big {
                s.y += rand::random_range(0..=2);
            } else {
                s.y += rand::random_range(0..=1);
            }
        }

        for x in 0..200usize {
            if rand::random_ratio(1, 20) {
                self.snow.push(Snow {
                    x,
                    y: 0,
                    big: rand::random_bool(0.5),
                });
            }
        }
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let row_count = area.height as usize;
        let col_count = area.width as usize;
        let title = Line::from(" Merry Christmas! ".bold());

        let block = Block::new().title_bottom(title.centered());

        let mut tree = (0..row_count / 2)
            .map(|r| {
                let line = vec!["*"; r * 2 + 1];
                Line::from(
                    line.iter()
                        .enumerate()
                        .map(|(c, x)| {
                            if r % 3 == 2 && c % 3 == 2 && c + 1 < line.len() {
                                if rand::random() {
                                    x.yellow().bold()
                                } else {
                                    x.yellow()
                                }
                                .into()
                            } else {
                                let tree_green = Color::Rgb(0x10, 0x77, 0x20);
                                x.fg(tree_green).into()
                            }
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>();

        tree.append(
            &mut (0..row_count / 4)
                .map(|_| {
                    "*".repeat(row_count / 8)
                        .fg(Color::Rgb(0x55, 0x45, 0x45))
                        .into()
                })
                .collect::<Vec<_>>(),
        );

        let tree_lines = Text::from(tree);

        let mut snow_buf = vec![vec![' '; col_count]; row_count];
        for s in &self.snow {
            let ch = if s.big { '*' } else { '.' };
            if snow_buf.get(s.y).is_some_and(|r| r.get(s.x).is_some()) {
                snow_buf[s.y][s.x] = ch;
            }
        }

        let snow = Text::from(
            snow_buf
                .iter()
                .map(|l| l.iter().collect::<String>().into())
                .collect::<Vec<_>>(),
        );

        Paragraph::new(snow).centered().render(area, buf);

        Paragraph::new(tree_lines)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}
