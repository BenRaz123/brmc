use crate::{State, };
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    prelude::Backend,
    widgets::{Block, Borders, List, ListItem, ListState},
};
use ratatui_form::{Form, FormResult, Validator};

use std::{
    io::{self, Read, Stdout, Write},
    process::exit,
};

struct NumValidator;

impl Validator for NumValidator {
    fn validate(&self, value: &str) -> Result<(), String> {
        if let Err(_) = value.parse::<usize>() {
            return Err("Could not parse number".into());
        }
        Ok(())
    }
}

/*pub fn request_host_info<B: Backend, Channel>(
    st: &mut State<'_, Channel>,
    t: &mut Terminal<B>,
) -> io::Result<()>
where
    Channel: Read + Write,
{
    //TODO: use blocks
    let mut form = Form::builder()
        .title("Host Information")
        .text("imap_addr", "IMAP Host")
        .placeholder("imap.gmail.com")
        .required()
        .done()
        .text("imap_port", "IMAP Port")
        .placeholder("993")
        .required()
        .validator(Box::new(NumValidator))
        .done()
        .text("smtp_addr", "SMTP Host")
        .placeholder("smtp.gmail.com")
        .required()
        .done()
        .text("smtp_port", "SMTP Port")
        .placeholder("993")
        .required()
        .validator(Box::new(NumValidator))
        .done()
        .build();
    loop {
        t.draw(|f| {
            form.render(f.area(), f.buffer_mut());
        })
        .unwrap(); //TODO:Remove
        if let Event::Key(key_event) = event::read()? {
            // Quick exit with Ctrl+C
            if key_event.code == KeyCode::Char('c')
                && key_event.modifiers.contains(event::KeyModifiers::CONTROL)
            {
                break;
            }

            form.handle_input(key_event);

            match form.result() {
                FormResult::Submitted => {
                    // Write JSON and exit
                    execute!(io::stdout(), LeaveAlternateScreen);
                    CONF.lock().unwrap().host = Some(
                        Host::from_json_value(form.to_json())
                            .expect("form must produce that json value"),
                    );
                    dbg!(&CONF.lock().unwrap().host);
                    exit(0);
                }
                FormResult::Cancelled => {
                    break;
                }
                FormResult::Active => {}
            }
        }
    }
    Ok(())
}*/

pub fn choose_list<C: Read + Write>(
    st: &mut State<'_, C>,
    mut term: Terminal<CrosstermBackend<Stdout>>,
    items: Vec<String>,
    title: &str,
) -> Result<usize, Box<dyn std::error::Error>> {
    let items: Vec<ListItem> = items.into_iter().map(|item| ListItem::new(item)).collect();

    let mut state = ListState::default();
    state.select(Some(0));

    loop {
        term.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(0)])
                .split(f.area());

            let list = List::new(items.clone())
                .block(Block::default().title(title).borders(Borders::ALL))
                .highlight_symbol(st.config.strings.selected.as_str());

            f.render_stateful_widget(list, chunks[0], &mut state);
        })?;

        if let Event::Key(key) = event::read()? {
            let keys = &st.config.keys;
            match key.code {
                KeyCode::Char('q') => break,
                k if k == keys.down => {
                    let i = state.selected().unwrap();
                    let next = if i >= items.len() - 1 { 0 } else { i + 1 };
                    state.select(Some(next));
                }
                k if k == keys.up => {
                    let i = state.selected().unwrap();
                    let prev = if i == 0 { items.len() - 1 } else { i - 1 };
                    state.select(Some(prev));
                }
                k if k == keys.enter => {
                    println!("Selected: {:?}", state.selected());
                    break;
                }
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    execute!(term.backend_mut(), LeaveAlternateScreen)?;
    term.show_cursor()?;
    Ok(state.selected().unwrap())
}

pub fn start() -> Terminal<CrosstermBackend<Stdout>> {
    if let Err(_) = enable_raw_mode() {
        eprintln!("not interactive");
        exit(1);
    };
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen);
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = match Terminal::new(backend) {
        Ok(term) => term,
        Err(e) => {
            eprintln!("couldn't make terminal!");
            exit(1);
        }
    };
    return terminal;
}
