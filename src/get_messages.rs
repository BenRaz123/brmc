use imap::types::{Mailbox, Uid};
use native_tls::TlsStream;
use thiserror::Error;

use crate::State;
use crate::cache::MailBox;
use crate::config::{GetUserError, Imap};
use imap::Session;
use std::io;
use std::io::{Read, Write};
use std::net::TcpStream;

#[derive(Error, Debug)]
pub enum ImapConnError {
    #[error("problem getting the current user")]
    NoUser(#[from] GetUserError),
    #[error("problem starting tls")]
    TLS(#[from] native_tls::Error),
    #[error("error starting imap connection")]
    IMAP(#[from] imap::Error),
    #[error("error logging in to IMAP connection")]
    Auth(imap::Error),
}

#[derive(Debug, Error)]
pub enum ImapError {
    #[error("couldn't make connection: {0}")]
    MakeConnection(#[from] ImapConnError),
    #[error("couldn't fetch: {0}")]
    FetchError(#[from] imap::Error),
}

type ImapSession = Session<TlsStream<TcpStream>>;

impl State<'_, TlsStream<TcpStream>> {
    pub fn imap_make_connection(&mut self) -> Result<Session<TlsStream<TcpStream>>, ImapConnError> {
        let user = self.config.get_default_user()?;
        let Imap { addr, port } = &user.imap;
        let port = port.unwrap_or(Imap::DEFAULT_PORT);
        let addr = addr.as_str();
        let tls = native_tls::TlsConnector::builder().build()?;
        let client = imap::connect((addr, port), addr, &tls)?;

        match client.login(&user.email, &user.password) {
            Err((e, _c)) => {
                //TODO: prompt (with ::ui module) for correct pasword
                Err(ImapConnError::Auth(e))
            }
            Ok(session) => Ok(session),
        }
    }

    pub fn imap_uid_search(
        &mut self,
        conn: &ImapSession,
        query: impl AsRef<str>,
    ) -> imap::Result<Vec<Uid>> {
        let mut results: Vec<Uid> = self
            .imap
            .as_mut()
            .unwrap()
            .uid_search(query)?
            .into_iter()
            .collect();
        results.sort();
        Ok(results)
    }

    pub fn imap_fetch_all(&mut self, conn: &ImapSession) -> imap::Result<()> {
        let uid_string = self
            .imap_uid_search(conn, "ALL")?
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(",");
        dbg!(&uid_string);
        let fetch = self
            .imap
            .as_mut()
            .unwrap()
            .uid_fetch(uid_string, "BODY.PEEK[HEADER.FIELDS (SUBJECT FROM TO)]")?;
        for eml in &fetch {
            println!(
                "#{seq}: ({uid}) \"{subj}\"",
                seq = eml.message,
                uid = eml.uid.unwrap_or(0),
                subj = str::from_utf8(eml.header().unwrap_or(b"<NO SUBJECT>"))
                    .unwrap()
                    .trim(),
            );
        }
        Ok(())
    }

    pub fn get_mbox(&self, mbox_name: &str) -> Result<MailBox<'_>> {
        let conn = self.imap_make_connection()?;
    }
}
