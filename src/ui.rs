use ratatui::{
    Frame,
    layout::{Constraint, Flex, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Gauge, LineGauge, Padding, Paragraph, Row, Sparkline, Table},
};

use crate::app::{App, Mode, SortBy};
use crate::history::History;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let mid_height = (app.disk_info.len() as u16 + 2).clamp(3, 8);

    let [top_area, mid_area, table_area, status_area] = Layout::vertical([
        Constraint::Length(10),
        Constraint::Length(mid_height),
        Constraint::Min(5),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    let [mem_area, disk_area] =
        Layout::horizontal([Constraint::Fill(2), Constraint::Fill(1)]).areas(mid_area);

    let [cpu_area, net_area] =
        Layout::horizontal([Constraint::Fill(2), Constraint::Fill(1)]).areas(top_area);

    draw_cpu_panel(frame, cpu_area, app);
    draw_net_panel(frame, net_area, app);

    let mem = app.mem_percent();
    frame.render_widget(
        Gauge::default()
            .block(Block::bordered().title(format!(
                " Memory {} / {}",
                format_bytes(app.used_memory()),
                format_bytes(app.total_memory())
            )))
            .gauge_style(Style::default().fg(Color::Green))
            .percent(mem.clamp(0.0, 100.0) as u16)
            .label(format!("{mem:.1}%")),
        mem_area,
    );

    draw_disk_panel(frame, disk_area, app);

    draw_process_table(frame, table_area, app);

    let status = match app.status_message() {
        Some(message) => Line::from(message).style(Style::default().fg(Color::Yellow)),
        None => Line::from(" ? help · / filter · s sort · x kill · q quit")
            .style(Style::default().fg(Color::Gray)),
    };
    frame.render_widget(status, status_area);

    match &app.mode {
        Mode::Help => draw_help_popup(frame),
        Mode::ConfirmKill { pid, name } => draw_kill_popup(frame, *pid, name),
        Mode::Normal | Mode::Filter => {}
    }
}

fn draw_process_table(frame: &mut Frame, area: Rect, app: &mut App) {
    let label = |text: &str, col: SortBy| {
        if app.sort_by != col {
            return text.to_string();
        }
        let arrow = match col {
            SortBy::Pid | SortBy::Name => "▲",
            SortBy::Cpu | SortBy::Memory => "▼",
        };
        format!("{text} {arrow}")
    };

    let header = Row::new([
        label("PID", SortBy::Pid),
        label("Name", SortBy::Name),
        label("CPU%", SortBy::Cpu),
        label("Memory", SortBy::Memory),
    ])
    .style(
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    );

    let rows = app.processes.iter().map(|p| {
        Row::new([
            p.pid.to_string(),
            p.name.clone(),
            format!("{:.1}", p.cpu),
            format_bytes(p.memory),
        ])
    });

    let width = [
        Constraint::Length(8),
        Constraint::Min(10),
        Constraint::Length(7),
        Constraint::Length(10),
    ];

    let title = match (&app.mode, app.filter.is_empty()) {
        (Mode::Filter, _) => format!(" Filter: {}_ (Enter apply · Esc clear) ", app.filter),
        (_, false) => format!(
            " Processes matching \"{}\" · {} shown · Esc clears ",
            app.filter,
            app.processes.len()
        ),
        (_, true) => " Processes (? help) ".to_string(),
    };

    let border_style = if app.mode == Mode::Filter {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };

    let table = Table::new(rows, width)
        .header(header)
        .block(Block::bordered().title(title).border_style(border_style))
        .row_highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    frame.render_stateful_widget(table, area, &mut app.table_state);
}

fn draw_kill_popup(frame: &mut Frame, pid: u32, name: &str) {
    let area = centered_rect(50, 7, frame.area());
    let bold = Style::default().add_modifier(Modifier::BOLD);

    let text = vec![
        Line::from(vec![
            Span::raw("Kill "),
            Span::styled(name, bold),
            Span::raw(format!(" (PID {pid})? ")),
        ])
        .centered(),
        Line::from(""),
        Line::from(vec![
            Span::styled("y", bold.fg(Color::Green)),
            Span::raw(" yes    "),
            Span::styled("n", bold.fg(Color::Red)),
            Span::raw(" no"),
        ])
        .centered(),
    ];

    let popup = Paragraph::new(text).block(
        Block::bordered()
            .title(" Confirm ")
            .border_style(Style::default().fg(Color::Red))
            .padding(Padding::vertical(1)),
    );

    frame.render_widget(Clear, area);
    frame.render_widget(popup, area);
}

fn format_bytes(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    const TIB: f64 = GIB * 1024.0;
    let b = bytes as f64;
    if b >= TIB {
        format!("{:.1} TiB", b / TIB)
    } else if b >= GIB {
        format!("{:.1} GiB", b / GIB)
    } else {
        format!("{:.1} MiB", b / MIB)
    }
}

fn format_rate(bytes_per_sec: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;

    let b = bytes_per_sec as f64;
    if b >= MIB {
        format!("{:.1} MiB/s", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KiB/s", b / KIB)
    } else {
        format!("{bytes_per_sec} B/s")
    }
}

const CORE_COL_WIDTH: u16 = 20;

fn draw_cpu_panel(frame: &mut Frame, area: Rect, app: &App) {
    // outer border
    let threads = app.per_core.len();
    let counts = match app.physical_cores {
        Some(cores) => format!("{cores}C/{threads}T"),
        None => format!("{threads}T"),
    };
    let block = Block::bordered().title(format!(
        " {} · {counts} · {:.1}% ",
        app.cpu_brand,
        app.cpu_percent()
    ));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows_per_col = (inner.height as usize).max(1);
    let cols = app.per_core.len().div_ceil(rows_per_col);
    let cores_width = (cols as u16 * CORE_COL_WIDTH).min(inner.width / 2);

    let [cpu_graph_area, cores_area] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Length(cores_width)]).areas(inner);

    let data = app.cpu_history.recent(cpu_graph_area.width as usize);

    frame.render_widget(
        Sparkline::default()
            .style(Style::default().fg(Color::Cyan))
            .max(100)
            .data(&data),
        cpu_graph_area,
    );

    if cols == 0 {
        return;
    }

    let col_areas = Layout::horizontal(vec![Constraint::Ratio(1, cols as u32); cols])
        .spacing(1)
        .split(cores_area);

    for (i, history) in app.per_core.iter().enumerate() {
        let col = col_areas[i / rows_per_col];
        let row = (i % rows_per_col) as u16;
        let cell = Rect {
            x: col.x,
            y: col.y + row,
            width: col.width,
            height: 1,
        };

        let percent = history.latest().unwrap_or(0);
        frame.render_widget(
            LineGauge::default()
                .ratio((percent as f64 / 100.0).min(1.0))
                .label(format!("C{:>3}{percent:>3}%", i + 1))
                .filled_style(Style::default().fg(load_colour(percent)))
                .filled_symbol("━")
                .unfilled_symbol("━")
                .unfilled_style(Style::default().fg(Color::DarkGray)),
            cell,
        );
    }
}

fn load_colour(percent: u64) -> Color {
    match percent {
        0..50 => Color::Green,
        50..80 => Color::Yellow,
        _ => Color::Red,
    }
}

fn draw_net_panel(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered().title(" Network ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [down_area, up_area] =
        Layout::vertical([Constraint::Fill(1), Constraint::Fill(1)]).areas(inner);

    draw_rate_graph(frame, down_area, "↓", &app.net_receive, Color::Green);
    draw_rate_graph(frame, up_area, "↑", &app.net_transmit, Color::Magenta);
}

fn draw_rate_graph(frame: &mut Frame, area: Rect, arrow: &str, history: &History, color: Color) {
    let [label_area, graph_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(area);

    let data = history.recent(graph_area.width as usize);
    let latest = history.latest().unwrap_or(0);
    let peak = data.iter().copied().max().unwrap_or(0);

    frame.render_widget(
        Line::from(format!(
            "{arrow} {} (peak {})",
            format_rate(latest),
            format_rate(peak)
        ))
        .style(Style::default().fg(color)),
        label_area,
    );

    frame.render_widget(
        Sparkline::default()
            .style(Style::default().fg(color))
            .max(peak.max(1))
            .data(&data),
        graph_area,
    );
}

const KEYBINDINGS: &[(&str, &str)] = &[
    ("↑ / k", "Select previous process"),
    ("↓ / j", "Select next process"),
    ("s", "Cycle sort column"),
    ("?", "Toggle this help"),
    ("q / Esc", "Quit"),
    ("/", "Filter processes by name"),
    ("x / del", "Kill selected process"),
];

fn draw_help_popup(frame: &mut Frame) {
    let height = KEYBINDINGS.len() as u16 + 4;
    let area = centered_rect(44, height, frame.area());

    let lines: Vec<Line> = KEYBINDINGS
        .iter()
        .map(|(key, desc)| {
            Line::from(vec![
                Span::styled(
                    format!("{key:>9}  "),
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(*desc),
            ])
        })
        .collect();

    let popup = Paragraph::new(lines).block(
        Block::bordered()
            .title(" Help ")
            .title_bottom(Line::from(" Esc to close ").centered())
            .padding(Padding::vertical(1)),
    );

    frame.render_widget(Clear, area);
    frame.render_widget(popup, area);
}

fn draw_disk_panel(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered().title(" Disks ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Layout::vertical(vec![Constraint::Length(1); app.disk_info.len()]).split(inner);

    for (disk, row) in app.disk_info.iter().zip(rows.iter()) {
        let ratio = disk.used as f64 / disk.total as f64;
        let percent = (ratio * 100.0) as u64;

        frame.render_widget(
            LineGauge::default()
                .ratio(ratio.min(1.0))
                .label(format!(
                    "{:<10.10} {:>9} / {:<9}",
                    disk.mount,
                    format_bytes(disk.used),
                    format_bytes(disk.total),
                ))
                .filled_style(Style::default().fg(load_colour(percent)))
                .filled_symbol("━")
                .unfilled_symbol("━")
                .unfilled_style(Style::default().fg(Color::DarkGray)),
            *row,
        );
    }
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let [area] = Layout::horizontal([Constraint::Length(width)])
        .flex(Flex::Center)
        .areas(area);

    let [area] = Layout::vertical([Constraint::Length(height)])
        .flex(Flex::Center)
        .areas(area);
    area
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_rates() {
        assert_eq!(format_rate(0), "0 B/s");
        assert_eq!(format_rate(512), "512 B/s");
        assert_eq!(format_rate(1536), "1.5 KiB/s");
        assert_eq!(format_rate(5 * 1024 * 1024), "5.0 MiB/s");
    }

    #[test]
    fn centered_rect_is_centered() {
        let area = Rect::new(0, 0, 100, 50);
        assert_eq!(centered_rect(40, 10, area), Rect::new(30, 20, 40, 10));
    }

    #[test]
    fn formats_bytes() {
        assert_eq!(format_bytes(512 * 1024 * 1024), "512.0 MiB");
        assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.0 GiB");
        assert_eq!(format_bytes(2 * 1024u64.pow(4)), "2.0 TiB");
    }
}
