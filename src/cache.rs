use imap::types::{Flag, Uid};
use mail_parser::Address;
use mail_parser::parsers::fields::address::AddressParser;
use rusqlite::Connection;
use serde::{Serialize, Serializer};

pub type Blob = Vec<u8>;

pub struct Message<'a> {
    pub uid: Uid,
    pub flags: Vec<Flag<'a>>,
    pub internal_date: i64,
    pub fields: Blob,

    pub subject: Option<String>,
    pub from: Option<Address<'a>>,
    pub to: Option<Address<'a>>,
    pub cc: Option<Address<'a>>,
    pub bcc: Option<Address<'a>>,
}

pub struct MailBox<'a> {
    pub name: String,
    pub uid_validity: i64,
    pub uid_next: i64,
    pub messages: Vec<Message<'a>>,
}

impl MailBox<'_> {
    //TODO: make error type richer
    fn write_sql(&self, conn: &mut Connection) -> rusqlite::Result<()> {
        let tx = conn.transaction()?;
        tx.execute("PRAGMA foreign_keys = ON;", [])?;
        tx.execute(
            "CREATE TABLE IF NOT EXISTS mailboxes (
            id            INTEGER PRIMARY KEY NOT NULL,
            name          TEXT NOT NULL UNIQUE,
            uid_next      INTEGER NOT NULL,
            uid_validity  INTEGER NOT NULL
        ) STRICT",
            [],
        )?;

        tx.execute(
            "INSERT INTO mailboxes (name, uid_next, uid_validity) 
                VALUES (?1, ?2, ?3)
                ON CONFLICT(name) DO UPDATE SET
                    uid_validity=excluded.uid_validity,
                    uid_next=excluded.uid_next",
            (
                &self.name,
                self.uid_next.to_string(),
                self.uid_validity.to_string(),
            ),
        )?;

        let mbx_id: i64 = tx.query_row(
            "SELECT id FROM mailboxes WHERE name=?1",
            [&self.name],
            |r| r.get(0),
        )?;

        tx.execute(
            r#"CREATE TABLE IF NOT EXISTS messages (
             -- required fields
             id            INTEGER PRIMARY KEY NOT NULL,
             uid           INTEGER NOT NULL,
             flags         TEXT NOT NULL,
             fields        BLOB NOT NULL,
             mailbox_id    INTEGER NOT NULL,
             internal_date INTEGER NOT NULL,

             -- optional fields
             cc      TEXT,
             bcc     TEXT,
             "to"    TEXT,
             "from"  TEXT,
             subject TEXT,

             FOREIGN KEY(mailbox_id) REFERENCES mailboxes(id),

             -- uid + mailbox_id is a unique identifier for this database entry
             UNIQUE(uid, mailbox_id)
        ) STRICT"#,
            [],
        )?;
        let mut add_message = tx.prepare(
            r#"INSERT INTO messages (
                mailbox_id,
                uid,
                flags,
                internal_date,
                fields,
                subject,
                "from",
                "to",
                cc,
                bcc
            ) VALUES (
                ?1,
                ?2, 
                ?3, 
                ?4,
                ?5, 
                ?6, 
                ?7,
                ?8, 
                ?9, 
                ?10
            ) ON CONFLICT(uid,mailbox_id) DO UPDATE SET
                flags=excluded.flags,
                internal_date=excluded.internal_date,
                fields=excluded.fields,
                subject=excluded.subject,
                "from"=excluded."from",
                "to"=excluded."to",
                cc=excluded.cc,
                bcc=excluded.bcc
            "#,
        )?;

        let serialize_if_any = |x: Option<Address>| match x {
            Some(t) => Some(serde_json::to_string(&t).expect("couldn't convert to json")),
            None => None,
        };
        for msg in &self.messages {
            let Message {
                uid,
                flags,
                internal_date,
                fields,
                subject,
                from,
                to,
                cc,
                bcc,
            } = msg;
            add_message.execute((
                mbx_id,
                uid,
                flags_to_string(flags),
                internal_date,
                fields,
                subject,
                serialize_if_any(from.clone()),
                serialize_if_any(to.clone()),
                serialize_if_any(cc.clone()),
                serialize_if_any(bcc.clone()),
            ))?;
        }

        drop(add_message);
        tx.commit()?;
        Ok(())
    }
}

fn flags_to_string<'a>(flags: &[Flag<'a>]) -> String {
    flags
        .iter()
        .map(|flag| match flag {
            Flag::Seen => r#"\Seen"#.to_string(),
            Flag::Answered => r#"\Answered"#.to_string(),
            Flag::Flagged => r#"\Flagged"#.to_string(),
            Flag::Deleted => r#"\Deleted"#.to_string(),
            Flag::Draft => r#"\Draft"#.to_string(),
            Flag::Recent => r#"\Recent"#.to_string(),
            Flag::MayCreate => r#"\*"#.to_string(),
            Flag::Custom(f) => format!("${}", f),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn flags_from_string<'a>(s: &'a str) -> Option<Vec<Flag<'a>>> {
    let mut ret = Vec::new();
    let split = s.split(" ");
    for flag in split {
        ret.push(match flag {
            s if s.starts_with("$") => Flag::Custom(std::borrow::Cow::Borrowed(&s[1..])),
            r#"\Seen"# => Flag::Seen,
            r#"\Answered"# => Flag::Answered,
            r#"\Flagged"# => Flag::Flagged,
            r#"\Deleted"# => Flag::Deleted,
            r#"\Draft"# => Flag::Draft,
            r#"\Recent"# => Flag::Recent,
            r#"\*"# => Flag::MayCreate,
            _ => return None,
        });
    }
    Some(ret)
}
