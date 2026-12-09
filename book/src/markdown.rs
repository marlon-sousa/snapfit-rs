//! Reads a chapter's Markdown, as CommonMark with tables, into the fences, headings, sections, links, lists and tables the book's checks look at.

mod lists;
mod tables;

pub(crate) use lists::numbered_item_openings;
pub(crate) use tables::first_cells_of_first_table;

use std::iter;
use std::ops::Range;

use pulldown_cmark::{CodeBlockKind, CowStr, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// A fenced code block, written with backticks or tildes, at the top level or inside a list or a quote.
pub(crate) struct Fence {
    /// The line its opening fence is on, counted from 1.
    pub(crate) line: usize,
    info: String,
    pub(crate) body: String,
}

impl Fence {
    /// The first word of the info string, which the site reads as the block's language or directive kind.
    pub(crate) fn language(&self) -> &str {
        self.info.split_whitespace().next().unwrap_or_default()
    }
}

pub(crate) struct Heading {
    pub(crate) level: HeadingLevel,
    pub(crate) text: String,
}

impl Heading {
    pub(crate) fn is_level_1(&self) -> bool {
        self.level == HeadingLevel::H1
    }

    pub(crate) fn is_level_2(&self) -> bool {
        self.level == HeadingLevel::H2
    }

    fn opens_section(&self, title_start: &str) -> bool {
        self.is_level_2() && self.text.starts_with(title_start)
    }
}

pub(crate) fn fences(text: &str) -> Vec<Fence> {
    let mut events = events(text).into_offset_iter();
    iter::from_fn(|| next_fence(text, &mut events)).collect()
}

pub(crate) fn headings(text: &str) -> Vec<Heading> {
    let mut events = events(text);
    iter::from_fn(|| next_heading(&mut events)).collect()
}

/// The events after the first level 2 heading whose text starts with `title_start`, up to the next level 2 heading; none when no heading matches.
pub(crate) fn section<'a>(text: &'a str, title_start: &str) -> impl Iterator<Item = Event<'a>> {
    let mut events = events(text);
    iter::from_fn(|| next_heading(&mut events)).find(|heading| heading.opens_section(title_start));
    events.take_while(is_not_a_section_start)
}

pub(crate) fn link_targets<'a>(
    events: impl Iterator<Item = Event<'a>>,
) -> impl Iterator<Item = String> {
    events.filter_map(link_target)
}

pub(crate) fn events(text: &str) -> Parser<'_> {
    Parser::new_ext(text, Options::ENABLE_TABLES)
}

fn next_fence<'a>(
    text: &str,
    events: &mut impl Iterator<Item = (Event<'a>, Range<usize>)>,
) -> Option<Fence> {
    let (info, start) = events.find_map(fence_opening)?;
    Some(Fence {
        line: text[..start].matches('\n').count() + 1,
        info: info.to_string(),
        body: text_until(events.map(event_of), TagEnd::CodeBlock),
    })
}

fn next_heading<'a>(events: &mut impl Iterator<Item = Event<'a>>) -> Option<Heading> {
    let level = events.find_map(heading_level)?;
    Some(Heading {
        level,
        text: text_until(events, TagEnd::Heading(level)),
    })
}

/// The text and inline code up to `end`, which is consumed, a line break read as a space.
fn text_until<'a>(events: impl Iterator<Item = Event<'a>>, end: TagEnd) -> String {
    let end = Event::End(end);
    events
        .take_while(|event| *event != end)
        .filter_map(text_of)
        .map(CowStr::into_string)
        .collect()
}

fn text_of(event: Event<'_>) -> Option<CowStr<'_>> {
    match event {
        Event::Text(text) | Event::Code(text) => Some(text),
        Event::SoftBreak | Event::HardBreak => Some(CowStr::Borrowed(" ")),
        _ => None,
    }
}

fn event_of<'a>((event, _): (Event<'a>, Range<usize>)) -> Event<'a> {
    event
}

fn fence_opening<'a>((event, range): (Event<'a>, Range<usize>)) -> Option<(CowStr<'a>, usize)> {
    match event {
        Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => Some((info, range.start)),
        _ => None,
    }
}

fn heading_level(event: Event<'_>) -> Option<HeadingLevel> {
    match event {
        Event::Start(Tag::Heading { level, .. }) => Some(level),
        _ => None,
    }
}

fn link_target(event: Event<'_>) -> Option<String> {
    match event {
        Event::Start(Tag::Link { dest_url, .. }) => Some(dest_url.to_string()),
        _ => None,
    }
}

fn is_not_a_section_start(event: &Event<'_>) -> bool {
    !matches!(
        event,
        Event::Start(Tag::Heading {
            level: HeadingLevel::H2,
            ..
        })
    )
}

#[cfg(test)]
mod tests;
