mod utils;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use std::io;
use tui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Span, Spans},
    widgets::{Block, Borders, Paragraph},
};

fn main() -> Result<(), io::Error> {
    utils::ensure_file_exists("./tmp/data.json")?;
    let mut terminal = setup_terminal()?;

    run_app(&mut terminal)?;

    restore_terminal(&mut terminal)?;

    Ok(())
}

fn setup_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>, io::Error> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    Terminal::new(backend)
}

fn restore_terminal(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), io::Error> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<(), io::Error> {
    let mut input = String::new();
    let mut selected_index: usize = 0; // posisi cursor

    loop {
        let todos = utils::load_todos("./tmp/data.json").unwrap_or_default();

        // Biar cursor tidak keluar range
        if selected_index >= todos.len() && !todos.is_empty() {
            selected_index = todos.len() - 1;
        }

        terminal.draw(|f| {
            draw_ui(f, &input, &todos, selected_index);
        })?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    break;
                }
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    if let Some(todo) = todos.get(selected_index) {
                        let _ = utils::toggle_done("./tmp/data.json", todo.id);
                    }
                }
                KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    if let Some(toso) = todos.get(selected_index) {
                        let _ = utils::remove_todo("./tmp/data.json", toso.id);
                    }
                }
                KeyCode::Char(c) => input.push(c),
                KeyCode::Backspace => {
                    input.pop();
                }
                KeyCode::Enter => {
                    let _ = utils::add_todo("./tmp/data.json", input.to_string(), None::<String>);
                    input.clear();
                }
                KeyCode::Up => {
                    if selected_index > 0 {
                        selected_index = selected_index.saturating_sub(1);
                    }
                }
                KeyCode::Down => {
                    if selected_index + 1 < todos.len() {
                        selected_index += 1;
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

#[allow(clippy::uninlined_format_args)]
fn draw_ui(
    f: &mut tui::Frame<CrosstermBackend<io::Stdout>>,
    input: &str,
    todos: &[utils::Todo],
    selected_index: usize,
) {
    let size = f.size();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(size);

    // Header: input box
    let header = Paragraph::new(input.to_string())
        .block(Block::default().title("Input").borders(Borders::ALL))
        .style(Style::default().fg(Color::Yellow));

    // Body: daftar todos
    let body_text: Vec<Spans> = todos
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let status = if t.done { "[x]" } else { "[ ]" };
            let mut text = format!("{} {} - {}", status, t.id, t.title);

            if i == selected_index {
                text = format!("> {}", text); // tanda cursor
            } else {
                text = format!("  {}", text);
            }

            Spans::from(Span::raw(text))
        })
        .collect();

    let main = Paragraph::new(body_text).block(Block::default().borders(Borders::ALL));

    // Footer
    let span = Spans::from(Span::styled(
        "↑↓ to navigate, ctrl + c to toggle,ctrl + q to exit",
        Style::default().fg(Color::Yellow),
    ));
    let footer = Paragraph::new(span)
        .block(Block::default().borders(Borders::ALL))
        .alignment(tui::layout::Alignment::Left);

    f.render_widget(header, chunks[0]);
    f.render_widget(main, chunks[1]);
    f.render_widget(footer, chunks[2]);
}
