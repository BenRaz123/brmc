mod cache;
use std::process::exit;
mod config;
mod get_messages;
use std::collections::HashMap;
use std::io::{Read, Stdout, Write};

use cache::MailBox;
use config::{Config, Imap, Smtp, User};
use imap::Session;
use ratatui::{Terminal, prelude::CrosstermBackend};
mod ui;

struct State<'a, Channel: Read + Write> {
    //term: &'a mut Terminal<CrosstermBackend<Stdout>>,
    config: &'a mut Config,
    hdr_cache: HashMap<String, MailBox<'a>>,
    imap: Option<Session<Channel>>,
}

fn main() {
    println!("Hello World!");
}
