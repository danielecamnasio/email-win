//! Contact cards and recipient lists printed as PDF.

use sammail_model::vcard::Card;
use sammail_print as print;

use super::*;

const LINE: [u8; 3] = [0xC8, 0xC8, 0xC8];
const SHADE: [u8; 3] = [0xEE, 0xEE, 0xEE];
const MAX_ROWS: usize = 5_000;

fn run(text: impl Into<String>) -> print::Run {
    print::Run { text: text.into(), ..Default::default() }
}

fn bold(text: impl Into<String>) -> print::Run {
    print::Run { bold: true, ..run(text) }
}

/// A cell of a list: these lines, a line under it.
fn cell(lines: Vec<Vec<print::Run>>) -> print::Cell {
    print::Cell {
        blocks: vec![print::Block::Text(lines)],
        padding: Some([3.0, 4.0, 3.0, 4.0]),
        borders: [None, None, Some(print::Line { width: 0.5, color: LINE }), None],
        ..Default::default()
    }
}

/// A table across the page, its columns from the right in a document that reads so.
fn table(mut rows: Vec<Vec<print::Cell>>, rtl: bool) -> print::Block {
    if rtl {
        rows.iter_mut().for_each(|r| r.reverse());
    }
    print::Block::Table(print::Table { rows, width: Some(print::Width::Percent(100.0)), ..Default::default() })
}

/// A list: its heading row, then a row for each.
fn list(heading: Vec<String>, rows: Vec<Vec<print::Run>>, rtl: bool) -> print::Block {
    let mut all: Vec<Vec<print::Cell>> = Vec::with_capacity(rows.len() + 1);
    all.push(heading.into_iter().map(|h| print::Cell { background: Some(SHADE), ..cell(vec![vec![bold(h)]]) }).collect());
    all.extend(rows.into_iter().map(|r| r.into_iter().map(|run| cell(vec![vec![run]])).collect()));
    table(all, rtl)
}

impl Session {
    /// A word of SamMail's own, in the window's language.
    fn word(&self, english: &str) -> String {
        (self.mail_words.print.word)(english)
    }

    /// The PDF of a document of SamMail's own, in the fonts the window gives.
    pub fn pdf_of(&self, doc: &print::Doc) -> Vec<u8> {
        let fallbacks: Vec<&[u8]> = self.print_fallbacks.iter().map(|f| (**f).as_ref()).collect();
        let fonts = self.print_fonts.as_ref().map(|(r, b)| print::Fonts { regular: r, bold: b.as_deref(), fallbacks: &fallbacks, typefaces: &[] });
        print::pdf(doc, fonts)
    }

    /// A document with this title, header (lines with nothing to say left out), text and
    /// blocks, in the window's language.
    fn print_doc(&self, title: &str, header: Vec<(String, String)>, body: &str, blocks: Vec<print::Block>) -> print::Doc {
        let w = &self.mail_words.print;
        print::Doc {
            title: if title.trim().is_empty() { self.word("(no title)") } else { title.to_string() },
            header: header.into_iter().filter(|(_, v)| !v.trim().is_empty()).collect(),
            cut: w.cut.clone(),
            body: body.to_string(),
            blocks,
            rtl: w.rtl,
            paper: self.print_paper,
            ..Default::default()
        }
    }

    /// What a contact's number is, as Outlook names it.
    fn phone_kind(&self, kind: &str) -> String {
        self.word(match kind {
            "work" | "voice" => "Business",
            "home" => "Home",
            "cell" | "mobile" => "Mobile",
            "fax" => "Fax",
            "pager" => "Pager",
            "" => "Phone",
            _ => "Other",
        })
    }

    /// A contact's details as printed (issue #329): their name; company and job title, their
    /// addresses, numbers, postal addresses and birthday; then the notes.
    /// `v`, contact.update's params: the contact `uid` with the fields given changed (unsaved);
    /// none, a new one of these fields.
    pub fn contact_doc(&self, v: &Value) -> Result<print::Doc, CmdError> {
        let base = match p::str(v, "uid") {
            Some(uid) => self.find_person(uid).ok_or_else(|| CmdError::Params(format!("no contact `{uid}`")))?.card.clone(),
            None => Card::default(),
        };
        let c = &super::super::pim::card_from(v, base)?;
        let mut header = vec![
            (self.word("Nickname"), c.nickname()),
            (self.word("Company"), c.org.clone()),
            (self.word("Department"), c.department.clone()),
            (self.word("Job title"), c.title.clone()),
            (self.word("Profession"), c.role()),
        ];
        header.extend(c.emails.iter().map(|e| (self.word("Email"), e.value.clone())));
        header.extend(c.phones.iter().map(|ph| (self.phone_kind(&ph.kind), ph.value.clone())));
        header.extend(c.urls().into_iter().map(|u| (self.word("Web page"), u.value)));
        header.extend(c.ims().into_iter().map(|u| (self.word("IM address"), u.value)));
        for a in c.addresses.iter().filter(|a| !a.is_empty()) {
            let kind = self.word(match a.kind.as_str() {
                "work" => "Business",
                "home" => "Home",
                _ => "Other",
            });
            let place = format!("{} {}", a.postcode.trim(), a.city.trim());
            let lines: Vec<&str> = [a.street.trim(), place.trim(), a.region.trim(), a.country.trim()].into_iter().filter(|x| !x.is_empty()).collect();
            header.push((kind, lines.join("\n")));
        }
        let birthday = sammail_model::vcard::birthday_of(&c.birthday).unwrap_or_else(|| c.birthday.clone());
        header.push((self.word("Birthday"), birthday));
        header.push((self.word("Anniversary"), c.anniversary()));
        header.push((self.word("Categories"), c.categories().join(", ")));
        Ok(self.print_doc(&c.display(), header, &c.note, Vec::new()))
    }

    /// People as a list, as printed (issue #329): each one's name, company, first address and
    /// first number; `uids` in their order, everyone when it's empty.
    pub fn people_doc(&self, uids: &[String]) -> print::Doc {
        let everyone = self.people("");
        let people: Vec<&Card> = if uids.is_empty() {
            everyone.iter().map(|p| p.card).collect()
        } else {
            uids.iter().filter_map(|u| everyone.iter().find(|p| &p.card.uid == u).map(|p| p.card)).collect()
        };
        let first = |v: &[sammail_model::vcard::Typed]| v.first().map(|x| x.value.clone()).unwrap_or_default();
        let rows =
            people.iter().take(MAX_ROWS).map(|c| vec![bold(c.display()), run(c.org.clone()), run(first(&c.emails)), run(first(&c.phones))]).collect();
        let heading = ["Name", "Company", "Email", "Phone"].map(|h| self.word(h)).to_vec();
        self.print_doc(&self.word("Contacts"), Vec::new(), "", vec![list(heading, rows, self.mail_words.print.rtl)])
    }

}

/// The PDF of `doc` written to the params' `path`.
fn write(s: &Session, v: &Value, doc: &print::Doc) -> CmdResult {
    let path = p::req_str(v, "path")?;
    let bytes = s.pdf_of(doc);
    std::fs::write(path, &bytes).map_err(|e| CmdError::Failed(format!("{path}: {e}")))?;
    Ok(json!({"saved": path, "bytes": bytes.len()}))
}

pub(in crate::cmd) fn commands() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("contact.exportPdf", "Save contact as PDF", "People › Print", |s, v| {
            let doc = s.contact_doc(v)?;
            write(s, v, &doc)
        })
        .params(r#"{"uid"?: string, "path": string, … the fields of contact.update, not saved}"#)
        .asks(),
        CommandSpec::new("people.exportPdf", "Save people as PDF", "People › Print", |s, v| {
            let uids: Vec<String> =
                v.get("uids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
            let doc = s.people_doc(&uids);
            write(s, v, &doc)
        })
        .params(r#"{"uids"?: [string] (in this order; none: everyone), "path": string}"#)
        .asks(),
    ]
}
