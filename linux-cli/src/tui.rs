//! Interactive Terminal UI (`secure-vpn tui`) built with `ratatui` + `crossterm`.
//! Gives headless Linux/SSH users a sleek, zero-GUI dark dashboard mirroring the Desktop app.

use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Tabs, Wrap};
use ratatui::Terminal;
use securevpn_core::changelog::CHANGELOG;
use securevpn_core::models::{AppSettings, VpnProfile, VpnState};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Connection,
    Profiles,
    Settings,
    Logs,
    Changelog,
}

const TAB_TITLES: &[&str] = &[
    "1 Connection",
    "2 Profiles",
    "3 Settings",
    "4 Logs",
    "5 Changelog",
];

fn fmt_bytes(b: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut val = b as f64;
    let mut i = 0;
    while val >= 1024.0 && i + 1 < UNITS.len() {
        val /= 1024.0;
        i += 1;
    }
    format!("{val:.1} {}", UNITS[i])
}

pub trait TuiBackend {
    fn fetch_status(&self) -> VpnState;
    fn fetch_profiles(&self) -> Vec<VpnProfile>;
    fn fetch_settings(&self) -> AppSettings;
    fn fetch_logs(&self) -> Vec<String>;
    fn toggle_connect(&self, profile_id: Option<&str>) -> Result<String, String>;
    fn toggle_setting(&self, key: &str, value: bool) -> Result<(), String>;
}

pub fn run_tui(backend: &dyn TuiBackend) -> Result<(), String> {
    enable_raw_mode().map_err(|e| format!("Terminal raw mode failed: {e}"))?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen).map_err(|e| e.to_string())?;
    let term_backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(term_backend).map_err(|e| e.to_string())?;

    let mut active_tab = Tab::Connection;
    let mut profile_state = ListState::default();
    profile_state.select(Some(0));
    let mut settings_idx: usize = 0;
    let mut notice = String::from("Keys: [1-5] Tabs  [Enter/Space] Connect/Toggle  [↑/↓] Navigate  [q] Quit");

    let run_res = (|| -> Result<(), String> {
        loop {
            let status = backend.fetch_status();
            let profiles = backend.fetch_profiles();
            let settings = backend.fetch_settings();
            let logs = backend.fetch_logs();

            if profiles.is_empty() {
                profile_state.select(None);
            } else if profile_state.selected().map(|i| i >= profiles.len()).unwrap_or(true) {
                profile_state.select(Some(0));
            }

            terminal
                .draw(|f| {
                    let area = f.area();
                    let chunks = Layout::default()
                        .direction(Direction::Vertical)
                        .constraints([
                            Constraint::Length(3),
                            Constraint::Min(10),
                            Constraint::Length(3),
                        ])
                        .split(area);

                    let tab_idx = match active_tab {
                        Tab::Connection => 0,
                        Tab::Profiles => 1,
                        Tab::Settings => 2,
                        Tab::Logs => 3,
                        Tab::Changelog => 4,
                    };
                    let tabs = Tabs::new(TAB_TITLES.iter().copied())
                        .block(
                            Block::default()
                                .borders(Borders::ALL)
                                .border_style(Style::default().fg(Color::Rgb(59, 130, 246)))
                                .title(format!(" Secure VPN v{} — Linux TUI ", env!("CARGO_PKG_VERSION"))),
                        )
                        .select(tab_idx)
                        .highlight_style(
                            Style::default()
                                .fg(Color::Cyan)
                                .add_modifier(Modifier::BOLD),
                        );
                    f.render_widget(tabs, chunks[0]);

                    match active_tab {
                        Tab::Connection => {
                            let is_conn = status.status == "connected";
                            let badge_color = if is_conn { Color::Green } else { Color::Yellow };
                            let selected_name = profile_state
                                .selected()
                                .and_then(|i| profiles.get(i))
                                .map(|p| format!("{} ({} {}:{})", p.name, p.protocol.as_str().to_uppercase(), p.server_address, p.port))
                                .unwrap_or_else(|| "None — import via `secure-vpn sub add <url>` or `secure-vpn import <file.ovpn>`".into());
                            let lines = vec![
                                Line::from(vec![
                                    Span::raw("Status        : "),
                                    Span::styled(
                                        status.status.to_uppercase(),
                                        Style::default().fg(badge_color).add_modifier(Modifier::BOLD),
                                    ),
                                ]),
                                Line::from(format!("Server        : {selected_name}")),
                                Line::from(format!(
                                    "Mode / Core   : {} / {}",
                                    settings.connection_mode.to_uppercase(),
                                    status.stats.active_core.as_deref().unwrap_or(&settings.vpn_core)
                                )),
                                Line::from(format!(
                                    "Tunnel IP     : {}",
                                    if status.stats.private_ip.is_empty() { "-" } else { &status.stats.private_ip }
                                )),
                                Line::from(format!(
                                    "Download / Up : {} ({}/s)  |  {} ({}/s)",
                                    fmt_bytes(status.stats.total_downloaded),
                                    fmt_bytes(status.stats.download_speed),
                                    fmt_bytes(status.stats.total_uploaded),
                                    fmt_bytes(status.stats.upload_speed),
                                )),
                                Line::from(format!(
                                    "Protection    : Iran Bypass={} | Kill Switch={} | AdBlock={} | Fragment={}",
                                    if settings.bypass_iran_routes { "ON" } else { "OFF" },
                                    if settings.kill_switch { "ON" } else { "OFF" },
                                    if settings.block_ads { "ON" } else { "OFF" },
                                    if settings.tls_fragment { "ON" } else { "OFF" },
                                )),
                                Line::from(""),
                                Line::from(Span::styled(
                                    if is_conn {
                                        "Press [Enter] to DISCONNECT"
                                    } else {
                                        "Press [Enter] to CONNECT"
                                    },
                                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                                )),
                            ];
                            let p = Paragraph::new(lines)
                                .block(Block::default().borders(Borders::ALL).title(" Connection "))
                                .wrap(Wrap { trim: true });
                            f.render_widget(p, chunks[1]);
                        }
                        Tab::Profiles => {
                            let items: Vec<ListItem> = if profiles.is_empty() {
                                vec![ListItem::new("No profiles yet. Run `secure-vpn sub add <url>` or `secure-vpn import <file.ovpn>`.")]
                            } else {
                                profiles
                                    .iter()
                                    .enumerate()
                                    .map(|(idx, p)| {
                                        ListItem::new(format!(
                                            "{:>2}. [{}] {}  ({}:{})",
                                            idx + 1,
                                            p.protocol.as_str().to_uppercase(),
                                            p.name,
                                            p.server_address,
                                            p.port
                                        ))
                                    })
                                    .collect()
                            };
                            let list = List::new(items)
                                .block(Block::default().borders(Borders::ALL).title(" Profiles (Enter to Connect) "))
                                .highlight_style(Style::default().bg(Color::Rgb(30, 58, 138)).fg(Color::White).add_modifier(Modifier::BOLD))
                                .highlight_symbol("> ");
                            f.render_stateful_widget(list, chunks[1], &mut profile_state);
                        }
                        Tab::Settings => {
                            let rows = [
                                ("bypass-iran", "Bypass Iranian Websites & Local LAN", settings.bypass_iran_routes),
                                ("kill-switch", "Linux nftables Kill Switch", settings.kill_switch),
                                ("block-ads", "Block Ads & Trackers", settings.block_ads),
                                ("block-malware", "Block Malware & Phishing", settings.block_malware),
                                ("tls-fragment", "TLS Fragment (Anti-DPI)", settings.tls_fragment),
                                ("allow-lan", "Allow LAN Proxy Sharing", settings.allow_lan),
                                ("auto-connect", "Auto-Connect on Daemon Start", settings.auto_connect),
                                ("auto-failover", "Smart Auto-Failover", settings.auto_failover),
                            ];
                            let items: Vec<ListItem> = rows
                                .iter()
                                .map(|(_, label, val)| {
                                    ListItem::new(format!("[{}] {}", if *val { "x" } else { " " }, label))
                                })
                                .collect();
                            let mut st = ListState::default();
                            st.select(Some(settings_idx.min(rows.len() - 1)));
                            let list = List::new(items)
                                .block(Block::default().borders(Borders::ALL).title(" Settings (Space/Enter to Toggle) "))
                                .highlight_style(Style::default().bg(Color::Rgb(30, 58, 138)).fg(Color::White))
                                .highlight_symbol("> ");
                            f.render_stateful_widget(list, chunks[1], &mut st);
                        }
                        Tab::Logs => {
                            let lines: Vec<Line> = if logs.is_empty() {
                                vec![Line::from("No logs recorded yet.")]
                            } else {
                                logs.iter().rev().take(30).rev().map(|l| Line::from(l.as_str())).collect()
                            };
                            let p = Paragraph::new(lines)
                                .block(Block::default().borders(Borders::ALL).title(" Live Logs "))
                                .wrap(Wrap { trim: false });
                            f.render_widget(p, chunks[1]);
                        }
                        Tab::Changelog => {
                            let mut lines = Vec::new();
                            for entry in CHANGELOG {
                                lines.push(Line::from(Span::styled(
                                    format!("v{} ({}) — {}", entry.version, entry.date, entry.title),
                                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                                )));
                                for (tag, text) in entry.items {
                                    lines.push(Line::from(format!("  [{tag}] {text}")));
                                }
                                lines.push(Line::from(""));
                            }
                            let p = Paragraph::new(lines)
                                .block(Block::default().borders(Borders::ALL).title(" Changelog "))
                                .wrap(Wrap { trim: true });
                            f.render_widget(p, chunks[1]);
                        }
                    }

                    let footer = Paragraph::new(notice.as_str())
                        .block(Block::default().borders(Borders::ALL));
                    f.render_widget(footer, chunks[2]);
                })
                .map_err(|e| e.to_string())?;

            if event::poll(Duration::from_millis(500)).map_err(|e| e.to_string())? {
                if let Event::Key(key) = event::read().map_err(|e| e.to_string())? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        KeyCode::Char('1') => active_tab = Tab::Connection,
                        KeyCode::Char('2') => active_tab = Tab::Profiles,
                        KeyCode::Char('3') => active_tab = Tab::Settings,
                        KeyCode::Char('4') => active_tab = Tab::Logs,
                        KeyCode::Char('5') => active_tab = Tab::Changelog,
                        KeyCode::Up | KeyCode::Char('k') => {
                            if active_tab == Tab::Profiles && !profiles.is_empty() {
                                let i = profile_state.selected().unwrap_or(0);
                                profile_state.select(Some(i.saturating_sub(1)));
                            } else if active_tab == Tab::Settings {
                                settings_idx = settings_idx.saturating_sub(1);
                            }
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            if active_tab == Tab::Profiles && !profiles.is_empty() {
                                let i = profile_state.selected().unwrap_or(0);
                                profile_state.select(Some((i + 1).min(profiles.len() - 1)));
                            } else if active_tab == Tab::Settings {
                                settings_idx = (settings_idx + 1).min(7);
                            }
                        }
                        KeyCode::Enter | KeyCode::Char(' ') => {
                            if active_tab == Tab::Connection || active_tab == Tab::Profiles {
                                let sel = profile_state
                                    .selected()
                                    .and_then(|i| profiles.get(i))
                                    .map(|p| p.id.as_str());
                                match backend.toggle_connect(sel) {
                                    Ok(msg) => notice = msg,
                                    Err(err) => notice = format!("Error: {err}"),
                                }
                            } else if active_tab == Tab::Settings {
                                let map = [
                                    ("bypass-iran", !settings.bypass_iran_routes),
                                    ("kill-switch", !settings.kill_switch),
                                    ("block-ads", !settings.block_ads),
                                    ("block-malware", !settings.block_malware),
                                    ("tls-fragment", !settings.tls_fragment),
                                    ("allow-lan", !settings.allow_lan),
                                    ("auto-connect", !settings.auto_connect),
                                    ("auto-failover", !settings.auto_failover),
                                ];
                                if let Some(&(k, next_v)) = map.get(settings_idx) {
                                    match backend.toggle_setting(k, next_v) {
                                        Ok(()) => notice = format!("Updated {k} = {next_v}"),
                                        Err(err) => notice = format!("Error: {err}"),
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    })();

    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let _ = terminal.show_cursor();
    run_res
}
