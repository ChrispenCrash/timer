use crate::timer::RunningTimer;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

const GRADIENT_START: (u8, u8, u8) = (0x5A, 0x56, 0xE0);
const GRADIENT_END: (u8, u8, u8) = (0xEE, 0x6F, 0xF8);
pub const PADDING: u16 = 2;
const MAX_WIDTH: u16 = 80;
const SUFFIX_WIDTH: u16 = 16; // " Work finished!"

pub fn content_width(terminal_width: u16, fullscreen: bool) -> u16 {
    let mut width = terminal_width.saturating_sub(PADDING * 2 + SUFFIX_WIDTH + 1);
    if !fullscreen && width > MAX_WIDTH {
        width = MAX_WIDTH;
    }
    width.max(10)
}

pub fn render_timer(
    frame: &mut Frame,
    area: Rect,
    timer: &RunningTimer,
    time_format: &str,
    bar_width: u16,
) {
    let start_str = format_time(timer.wall_start, time_format);
    let end_str = format_time(timer.wall_end(), time_format);
    let suffix = bar_suffix(timer);
    let effective_bar_width = area
        .width
        .saturating_sub(suffix.len() as u16)
        .min(bar_width)
        .max(10);

    let mut header_spans = vec![
        Span::styled(start_str, Style::default().add_modifier(Modifier::BOLD)),
    ];

    if !timer.spec.name.is_empty() {
        header_spans.push(Span::raw(": "));
        header_spans.push(Span::styled(
            timer.spec.name.clone(),
            Style::default().add_modifier(Modifier::ITALIC),
        ));
    }

    header_spans.extend([
        Span::raw(" - "),
        Span::styled(end_str, Style::default().add_modifier(Modifier::BOLD)),
    ]);

    if !timer.is_finished() {
        let remaining = timer.remaining();
        let mins = remaining.as_secs() / 60;
        let secs = remaining.as_secs() % 60;
        let time_left = format!("{mins:02}:{secs:02}");
        header_spans.extend([
            Span::raw(" - "),
            Span::styled(time_left, Style::default().add_modifier(Modifier::BOLD)),
        ]);
    }

    let header = Paragraph::new(pad_line(Line::from(header_spans), area.width));
    frame.render_widget(header, Rect::new(area.x, area.y, area.width, 1));

    let bar_area = Rect::new(area.x, area.y + 1, area.width, 1);
    render_progress_bar(
        frame,
        bar_area,
        display_percent(timer),
        effective_bar_width,
        area.width,
        &suffix,
    );
}

fn finished_message(timer: &RunningTimer) -> String {
    if timer.spec.name.is_empty() {
        "finished!".into()
    } else {
        format!("{} finished!", timer.spec.name)
    }
}

fn bar_suffix(timer: &RunningTimer) -> String {
    if timer.is_finished() {
        format!(" {}", finished_message(timer))
    } else {
        format!(" {:>3}%", display_percent(timer))
    }
}

fn display_percent(timer: &RunningTimer) -> u16 {
    if timer.is_finished() {
        100
    } else {
        timer.percent().round() as u16
    }
    .min(100)
}

fn pad_line(line: Line, width: u16) -> Line {
    let used = line.width();
    if used < width as usize {
        let mut spans = line.spans;
        spans.push(Span::raw(" ".repeat(width as usize - used)));
        Line::from(spans)
    } else {
        line
    }
}

fn format_time(dt: chrono::DateTime<chrono::Local>, format: &str) -> String {
    match format.to_lowercase().as_str() {
        "24h" => dt.format("%H:%M").to_string(),
        _ => format_kitchen(dt),
    }
}

fn format_kitchen(dt: chrono::DateTime<chrono::Local>) -> String {
    let hour = dt.format("%I").to_string().parse::<u32>().unwrap_or(12);
    let hour = if hour == 0 { 12 } else { hour };
    let minute = dt.format("%M");
    let ampm = dt.format("%p");
    format!("{hour}:{minute}{ampm}")
}

fn render_progress_bar(
    frame: &mut Frame,
    area: Rect,
    percent: u16,
    bar_width: u16,
    line_width: u16,
    suffix: &str,
) {
    let percent = percent.min(100);
    let filled = if percent >= 100 {
        bar_width
    } else {
        ((bar_width as f64) * (percent as f64 / 100.0)).round() as u16
    };

    let mut spans = Vec::with_capacity(bar_width as usize + 1);

    for i in 0..bar_width {
        let t = if bar_width <= 1 {
            1.0
        } else {
            i as f64 / (bar_width - 1) as f64
        };
        let (r, g, b) = lerp_color(GRADIENT_START, GRADIENT_END, t);
        let ch = if i < filled { '█' } else { '░' };
        let color = if i < filled {
            Color::Rgb(r, g, b)
        } else {
            Color::DarkGray
        };
        spans.push(Span::styled(ch.to_string(), Style::default().fg(color)));
    }

    spans.push(Span::raw(suffix.to_string()));

    let bar = Paragraph::new(pad_line(Line::from(spans), line_width));
    frame.render_widget(bar, area);
}

fn lerp_color(start: (u8, u8, u8), end: (u8, u8, u8), t: f64) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    (
        (start.0 as f64 + (end.0 as f64 - start.0 as f64) * t) as u8,
        (start.1 as f64 + (end.1 as f64 - start.1 as f64) * t) as u8,
        (start.2 as f64 + (end.2 as f64 - start.2 as f64) * t) as u8,
    )
}

pub fn clear_line(frame: &mut Frame, area: Rect) {
    let line = Line::from(Span::raw(" ".repeat(area.width as usize)));
    frame.render_widget(Paragraph::new(line), area);
}

/// Render the status header.
///
/// `timer_part` is `Some((current, total))` for a numbered timer in a sequence.
/// `cycle_info` is `Some((current_cycle, total_cycles))` when looping, where
/// `total_cycles` is `None` for an infinite loop.
pub fn render_header(
    frame: &mut Frame,
    area: Rect,
    timer_part: Option<(usize, usize)>,
    cycle_info: Option<(u64, Option<u64>)>,
) {
    let mut text = String::new();

    if let Some((current, total)) = timer_part {
        text.push_str(&format!("Timer {current}/{total}"));
    }

    if let Some((current, total)) = cycle_info {
        if !text.is_empty() {
            text.push_str(" · ");
        }
        match total {
            Some(n) => text.push_str(&format!("Cycle {current}/{n}")),
            None => text.push_str(&format!("Cycle {current}")),
        }
    }

    let line = Line::from(vec![Span::styled(
        text,
        Style::default().add_modifier(Modifier::BOLD),
    )]);
    frame.render_widget(Paragraph::new(pad_line(line, area.width)), area);
}
