use crate::timer::{RunningTimer, TimerSpec};
use crate::ui;
use crossterm::{
    cursor::MoveTo,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::Rect,
    Terminal, TerminalOptions, Viewport,
};
use std::io::{self, stdout, Stdout};
use std::time::Duration;

const TICK_RATE: Duration = Duration::from_millis(80);

pub enum RunOutcome {
    Completed,
    Quit,
    Interrupted,
}

pub struct AppConfig {
    pub specs: Vec<TimerSpec>,
    pub parallel: bool,
    pub fullscreen: bool,
    pub time_format: String,
}

pub fn run(config: AppConfig) -> io::Result<RunOutcome> {
    enable_raw_mode()?;
    let mut stdout = stdout();
    if config.fullscreen {
        execute!(stdout, EnterAlternateScreen)?;
    }

    let viewport = if config.fullscreen {
        Viewport::Fullscreen
    } else {
        Viewport::Inline(viewport_height(&config))
    };

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::with_options(
        backend,
        TerminalOptions { viewport },
    )?;
    terminal.hide_cursor()?;

    let mut viewport_bottom = 0u16;
    let result = if config.parallel {
        run_parallel(&mut terminal, &config, &mut viewport_bottom)
    } else {
        run_sequential(&mut terminal, &config, &mut viewport_bottom)
    };

    restore_terminal(&mut terminal, config.fullscreen, viewport_bottom)?;
    result
}

fn restore_terminal(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    fullscreen: bool,
    viewport_bottom: u16,
) -> io::Result<()> {
    if !fullscreen && viewport_bottom > 0 {
        execute!(terminal.backend_mut(), MoveTo(0, viewport_bottom))?;
    }
    disable_raw_mode()?;
    if fullscreen {
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    }
    terminal.show_cursor()?;
    Ok(())
}

fn track_viewport_bottom(frame_area: Rect, viewport_bottom: &mut u16) {
    *viewport_bottom = (*viewport_bottom).max(frame_area.bottom());
}

fn run_sequential(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    config: &AppConfig,
    viewport_bottom: &mut u16,
) -> io::Result<RunOutcome> {
    let total = config.specs.len();
    let mut completed_timers: Vec<RunningTimer> = Vec::new();
    let mut current_index = 0usize;
    let mut active = RunningTimer::new(config.specs[0].clone());
    let show_header = total > 1;
    let content_height = sequential_content_height(total);

    loop {
        if event::poll(TICK_RATE)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(RunOutcome::Quit),
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(RunOutcome::Interrupted);
                        }
                        _ => {}
                    }
                }
            }
        }

        let size = terminal.size()?;
        let bar_width = ui::content_width(size.width, config.fullscreen);
        let timer_done = active.is_finished();

        terminal.draw(|frame| {
            track_viewport_bottom(frame.area(), viewport_bottom);
            let area = frame_area(frame.area(), config.fullscreen, content_height);
            let mut y = area.y;

            for timer in &completed_timers {
                ui::render_timer(
                    frame,
                    Rect::new(area.x, y, area.width, 2),
                    timer,
                    &config.time_format,
                    bar_width,
                );
                y += 2;
            }

            if show_header {
                ui::render_sequence_header(
                    frame,
                    Rect::new(area.x, y, area.width, 1),
                    current_index + 1,
                    total,
                );
                y += 1;
            }

            ui::render_timer(
                frame,
                Rect::new(area.x, y, area.width, 2),
                &active,
                &config.time_format,
                bar_width,
            );
            y += 2;

            while y < area.y + area.height {
                ui::clear_line(frame, Rect::new(area.x, y, area.width, 1));
                y += 1;
            }
        })?;

        if !timer_done {
            continue;
        }

        completed_timers.push(active);
        current_index += 1;
        if current_index >= total {
            draw_completed_stack(
                terminal,
                config,
                viewport_bottom,
                content_height,
                &completed_timers,
            )?;
            return Ok(RunOutcome::Completed);
        }

        active = RunningTimer::new(config.specs[current_index].clone());
    }
}

fn draw_completed_stack(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    config: &AppConfig,
    viewport_bottom: &mut u16,
    content_height: u16,
    completed_timers: &[RunningTimer],
) -> io::Result<()> {
    let size = terminal.size()?;
    let bar_width = ui::content_width(size.width, config.fullscreen);

    terminal.draw(|frame| {
        track_viewport_bottom(frame.area(), viewport_bottom);
        let area = frame_area(frame.area(), config.fullscreen, content_height);
        let mut y = area.y;

        for timer in completed_timers {
            ui::render_timer(
                frame,
                Rect::new(area.x, y, area.width, 2),
                timer,
                &config.time_format,
                bar_width,
            );
            y += 2;
        }

        while y < area.y + area.height {
            ui::clear_line(frame, Rect::new(area.x, y, area.width, 1));
            y += 1;
        }
    })?;

    Ok(())
}

fn run_parallel(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    config: &AppConfig,
    viewport_bottom: &mut u16,
) -> io::Result<RunOutcome> {
    let timers: Vec<RunningTimer> = config
        .specs
        .iter()
        .cloned()
        .map(RunningTimer::new)
        .collect();
    loop {
        if event::poll(TICK_RATE)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(RunOutcome::Quit),
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            return Ok(RunOutcome::Interrupted);
                        }
                        _ => {}
                    }
                }
            }
        }

        let size = terminal.size()?;
        let bar_width = ui::content_width(size.width, config.fullscreen);
        let block_height = (timers.len() as u16) * 2;
        let all_done = timers.iter().all(|t| t.is_finished());

        terminal.draw(|frame| {
            track_viewport_bottom(frame.area(), viewport_bottom);
            let area = frame_area(frame.area(), config.fullscreen, block_height);
            let mut y = area.y;

            for timer in &timers {
                ui::render_timer(
                    frame,
                    Rect::new(area.x, y, area.width, 2),
                    timer,
                    &config.time_format,
                    bar_width,
                );
                y += 2;
            }
        })?;

        if all_done {
            return Ok(RunOutcome::Completed);
        }
    }
}

fn sequential_content_height(total: usize) -> u16 {
    if total > 1 {
        1 + (total as u16) * 2
    } else {
        2
    }
}

fn viewport_height(config: &AppConfig) -> u16 {
    if config.parallel {
        (config.specs.len() as u16) * 2
    } else {
        sequential_content_height(config.specs.len())
    }
}

fn frame_area(full: Rect, fullscreen: bool, content_height: u16) -> Rect {
    let width = full.width.saturating_sub(ui::PADDING * 2);
    let height = content_height.min(full.height);

    if fullscreen {
        let y = full.y + full.height.saturating_sub(height) / 2;
        Rect::new(full.x + ui::PADDING, y, width, height)
    } else {
        // Inline viewport: `full` is the viewport rect in global terminal coordinates.
        Rect::new(full.x + ui::PADDING, full.y, width, height)
    }
}

