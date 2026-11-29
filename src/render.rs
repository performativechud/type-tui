use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, Screen};

const BG_COLOR: Color = Color::Rgb(8, 9, 11);
const TEXT_COLOR: Color = Color::Rgb(218, 220, 224);
const UNTYPED_COLOR: Color = Color::Rgb(102, 107, 117);
const WRONG_COLOR: Color = Color::Rgb(224, 82, 82);
const ACCENT_COLOR: Color = Color::Rgb(65, 105, 225);

pub fn draw_screen(frame: &mut ratatui::Frame, app: &App) {
    let size = frame.area();
    let bg_block = Block::default().style(Style::default().bg(BG_COLOR));
    frame.render_widget(bg_block, size);
    let size = frame.area();
    let bg_block = Block::default().style(Style::default().bg(BG_COLOR));
    frame.render_widget(bg_block, size);

    match app.screen {
        Screen::Typing => render_typing(frame, app),
        Screen::Results => render_results(frame, app),
        Screen::History => render_history(frame, app),
        Screen::Settings => render_settings(frame, app),
    }
}

fn render_typing(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Percentage(40),
            Constraint::Percentage(30),
        ])
        .split(f.area());

    let engine = &app.engine;
    let target_chars = engine.target_chars();
    let mut spans = Vec::new();

    for (i, &ch) in target_chars.iter().enumerate() {
        let style = if i < engine.current_index {
            match engine.statuses[i] {
                crate::engine::CharStatus::Correct => Style::default().fg(TEXT_COLOR),
                crate::engine::CharStatus::Incorrect => Style::default().fg(WRONG_COLOR),
                crate::engine::CharStatus::Untouched => Style::default().fg(UNTYPED_COLOR),
            }
        } else if i == engine.current_index {
            Style::default().fg(ACCENT_COLOR).bg(Color::Rgb(30, 40, 70))
        } else {
            Style::default().fg(UNTYPED_COLOR)
        };
        spans.push(Span::styled(ch.to_string(), style));
    }

    let p = Paragraph::new(Line::from(spans))
        .alignment(Alignment::Center)
        .style(Style::default().bg(BG_COLOR));
    f.render_widget(p, chunks[1]);
}

fn render_results(f: &mut Frame, app: &App) {
    let text = if let Some(res) = &app.last_results {
        format!(
            "Test Complete!\nWPM: {:.1}  |  Accuracy: {:.1}%\n\nPress Enter to restart",
            res.wpm, res.accuracy
        )
    } else {
        "No results available.\n\nPress Enter to restart".to_string()
    };
    let p = Paragraph::new(text)
        .alignment(Alignment::Center)
        .style(Style::default().fg(TEXT_COLOR).bg(BG_COLOR));
    f.render_widget(p, f.area());
}

fn render_history(f: &mut Frame, app: &App) {
    let mut text = String::from("--- History ---\n\n");
    if app.history.is_empty() {
        text.push_str("No test history recorded yet.\n");
    } else {
        for entry in app.history.iter().take(5) {
            text.push_str(&format!(
                "{} - WPM: {:.1}, Acc: {:.1}%, Mode: {}\n",
                entry.timestamp, entry.wpm, entry.accuracy, entry.mode
            ));
        }
    }
    text.push_str("\nPress Tab or Esc to return");
    let p = Paragraph::new(text)
        .alignment(Alignment::Center)
        .style(Style::default().fg(TEXT_COLOR).bg(BG_COLOR));
    f.render_widget(p, f.area());
}

fn render_settings(f: &mut Frame, app: &App) {
    let text = format!(
        "--- Settings ---\n\nCurrent Mode: {:?}\n\nPress Tab or Esc to return",
        app.settings.mode
    );
    let p = Paragraph::new(text)
        .alignment(Alignment::Center)
        .style(Style::default().fg(TEXT_COLOR).bg(BG_COLOR));
    f.render_widget(p, f.area());
}
