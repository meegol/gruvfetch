use std::{io, time::{Duration, Instant}};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Gauge},
    Terminal,
};
use sysinfo::System;

const GRUVBOX_BG: Color = Color::Rgb(40, 40, 40);
const GRUVBOX_FG: Color = Color::Rgb(235, 219, 178);
const GRUVBOX_RED: Color = Color::Rgb(251, 73, 52);
const GRUVBOX_YELLOW: Color = Color::Rgb(250, 189, 47);
const GRUVBOX_BLUE: Color = Color::Rgb(131, 165, 152);
const GRUVBOX_AQUA: Color = Color::Rgb(142, 192, 124);
const GRUVBOX_ORANGE: Color = Color::Rgb(254, 128, 25);
const GRUVBOX_GRAY: Color = Color::Rgb(146, 131, 116);

struct App {
    sys: System,
    username: String,
    hostname: String,
    os_name: String,
    kernel_version: String,
    uptime: u64,
    shell: String,
}

impl App {
    fn new() -> App {
        let mut sys = System::new_all();
        sys.refresh_all();
        App {
            sys,
            username: whoami::username(),
            hostname: whoami::fallible::hostname().unwrap_or_else(|_| "Unknown".to_string()),
            os_name: System::name().unwrap_or_else(|| "Unknown".to_string()),
            kernel_version: System::kernel_version().unwrap_or_else(|| "Unknown".to_string()),
            uptime: System::uptime(),
            shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string()).split('/').last().unwrap_or("sh").to_string(),
        }
    }

    fn update(&mut self) {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.uptime = System::uptime();
    }
}

fn main() -> Result<(), io::Error> {
    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create app and run it
    let res = run_app(&mut terminal, App::new());

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, mut app: App) -> io::Result<()> {
    let tick_rate = Duration::from_millis(1000);
    let mut last_tick = Instant::now();
    loop {
        terminal.draw(|f| ui(f, &app))?;

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::from_secs(0));
        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                if let KeyCode::Char('q') = key.code {
                    return Ok(());
                }
            }
        }
        if last_tick.elapsed() >= tick_rate {
            app.update();
            last_tick = Instant::now();
        }
    }
}

fn ui(f: &mut ratatui::Frame, app: &App) {
    let size = f.area();
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(size);

    let logo = vec![
        Line::from(""),
        Line::from(""),
        Line::from(vec![Span::styled("  ▄████▄   ▄██  ████████", Style::default().fg(GRUVBOX_RED).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled(" ▐█▀    ▀  ███     ██    ", Style::default().fg(GRUVBOX_RED).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled(" ▐█  ▀███  ███     ██    ", Style::default().fg(GRUVBOX_ORANGE).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled(" ▐█▄    █  ███     ██    ", Style::default().fg(GRUVBOX_ORANGE).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled("  ▀█████▀  ▀██     ██    ", Style::default().fg(GRUVBOX_YELLOW).add_modifier(Modifier::BOLD))]),
        Line::from(""),
        Line::from(vec![Span::styled("      ▄████▄   ▄   ▄  ██████▄ ", Style::default().fg(GRUVBOX_RED).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled("     ▐█▀    ▀ ▐█   █▌ ▐█    █▌", Style::default().fg(GRUVBOX_RED).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled("     ▐█  ▀███ ▐█   █▌ ▐█    █▌", Style::default().fg(GRUVBOX_ORANGE).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled("     ▐█▄    █ ▐█   █▌ ▐█    █▌", Style::default().fg(GRUVBOX_ORANGE).add_modifier(Modifier::BOLD))]),
        Line::from(vec![Span::styled("      ▀█████▀  ▀████▀  ██████▀ ", Style::default().fg(GRUVBOX_YELLOW).add_modifier(Modifier::BOLD))]),
        Line::from(""),
        Line::from(Span::styled("(q) to quit", Style::default().fg(GRUVBOX_GRAY).add_modifier(Modifier::DIM))),
    ];

    let logo_para = Paragraph::new(logo)
        .block(Block::default().borders(Borders::NONE))
        .alignment(ratatui::layout::Alignment::Center);
    f.render_widget(logo_para, chunks[0]);

    let uptime_h = app.uptime / 3600;
    let uptime_m = (app.uptime % 3600) / 60;

    let cpu_usage = app.sys.global_cpu_usage();
    let mem_total = app.sys.total_memory() as f32;
    let mem_used = app.sys.used_memory() as f32;
    let mem_ratio = mem_used / mem_total;

    let info = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled(format!("  {}", app.username), Style::default().fg(GRUVBOX_RED).add_modifier(Modifier::BOLD)),
            Span::styled(" @ ", Style::default().fg(GRUVBOX_FG)),
            Span::styled(format!("{}", app.hostname), Style::default().fg(GRUVBOX_RED).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(Span::styled(" ---------------------------", Style::default().fg(GRUVBOX_GRAY))),
        Line::from(vec![
            Span::styled("  OS:      ", Style::default().fg(GRUVBOX_YELLOW).add_modifier(Modifier::BOLD)),
            Span::styled(&app.os_name, Style::default().fg(GRUVBOX_FG)),
        ]),
        Line::from(vec![
            Span::styled("  Kernel:  ", Style::default().fg(GRUVBOX_ORANGE).add_modifier(Modifier::BOLD)),
            Span::styled(&app.kernel_version, Style::default().fg(GRUVBOX_FG)),
        ]),
        Line::from(vec![
            Span::styled("  Shell:   ", Style::default().fg(GRUVBOX_BLUE).add_modifier(Modifier::BOLD)),
            Span::styled(&app.shell, Style::default().fg(GRUVBOX_FG)),
        ]),
        Line::from(vec![
            Span::styled(" 󱎫 Uptime:  ", Style::default().fg(GRUVBOX_YELLOW).add_modifier(Modifier::BOLD)),
            Span::styled(format!("{}h {}m", uptime_h, uptime_m), Style::default().fg(GRUVBOX_FG)),
        ]),
        Line::from(""),
        Line::from(Span::styled(" 󰻠 CPU:", Style::default().fg(GRUVBOX_AQUA).add_modifier(Modifier::BOLD))),
    ];

    let info_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(9), // Text info
            Constraint::Length(1), // CPU gauge
            Constraint::Length(1), // Spacer
            Constraint::Length(1), // Memory label
            Constraint::Length(1), // Memory gauge
        ])
        .split(chunks[1]);

    f.render_widget(Paragraph::new(info), info_chunks[0]);

    let cpu_gauge = Gauge::default()
        .block(Block::default().borders(Borders::NONE).padding(ratatui::widgets::Padding::horizontal(1)))
        .gauge_style(Style::default().fg(GRUVBOX_AQUA).bg(GRUVBOX_BG))
        .ratio(cpu_usage as f64 / 100.0)
        .label(format!("{:.0}%", cpu_usage));
    f.render_widget(cpu_gauge, info_chunks[1]);

    f.render_widget(Paragraph::new(vec![Line::from(Span::styled(" 󰍛 Memory:", Style::default().fg(GRUVBOX_ORANGE).add_modifier(Modifier::BOLD)))]), info_chunks[3]);

    let mem_gauge = Gauge::default()
        .block(Block::default().borders(Borders::NONE).padding(ratatui::widgets::Padding::horizontal(1)))
        .gauge_style(Style::default().fg(GRUVBOX_ORANGE).bg(GRUVBOX_BG))
        .ratio(mem_ratio as f64)
        .label(format!("{:.1}G / {:.1}G", mem_used / 1e9, mem_total / 1e9));
    f.render_widget(mem_gauge, info_chunks[4]);
}
