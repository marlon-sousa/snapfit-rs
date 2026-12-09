//! Reads the bold text that opens the items of numbered lists, which name the problems of Part 1 and their answers.

use std::iter::{self, Peekable};

use pulldown_cmark::{Event, Tag, TagEnd};

use super::text_until;

#[derive(PartialEq)]
enum ListKind {
    Numbered,
    Bulleted,
}

impl ListKind {
    fn of(first_number: Option<u64>) -> Self {
        match first_number {
            Some(_) => Self::Numbered,
            None => Self::Bulleted,
        }
    }
}

/// The bold text that opens each item of a numbered list, at any depth.
pub(crate) fn numbered_item_openings<'a>(events: impl Iterator<Item = Event<'a>>) -> Vec<String> {
    let mut events = events.peekable();
    let mut open_lists = Vec::new();
    iter::from_fn(|| next_numbered_item_opening(&mut events, &mut open_lists)).collect()
}

/// Walks the events up to the next item that opens with bold text inside a numbered list, keeping in `open_lists` the kind of each list it is inside.
fn next_numbered_item_opening<'a>(
    events: &mut Peekable<impl Iterator<Item = Event<'a>>>,
    open_lists: &mut Vec<ListKind>,
) -> Option<String> {
    loop {
        match events.next()? {
            Event::Start(Tag::List(first_number)) => open_lists.push(ListKind::of(first_number)),
            Event::End(TagEnd::List(_)) => {
                open_lists.pop();
            }
            Event::Start(Tag::Item) if open_lists.last() == Some(&ListKind::Numbered) => {
                if let Some(opening) = opening_bold(events) {
                    return Some(opening);
                }
            }
            _ => {}
        }
    }
}

/// The bold text an item opens with, read only when the item opens with it.
fn opening_bold<'a>(events: &mut Peekable<impl Iterator<Item = Event<'a>>>) -> Option<String> {
    events.next_if_eq(&Event::Start(Tag::Paragraph));
    events.next_if_eq(&Event::Start(Tag::Strong))?;
    Some(text_until(events, TagEnd::Strong))
}
