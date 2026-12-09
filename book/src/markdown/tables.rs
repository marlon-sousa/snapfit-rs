//! Reads the first cells of a table, which list the problems of Part 1 beside their answers.

use std::iter;

use pulldown_cmark::{Event, Tag, TagEnd};

use super::text_until;

/// The head's cells sit in no table row, so only body rows are read.
pub(crate) fn first_cells_of_first_table<'a>(
    events: impl Iterator<Item = Event<'a>>,
) -> Vec<String> {
    let mut body = events.take_while(is_not_a_table_end);
    iter::from_fn(|| next_first_cell(&mut body)).collect()
}

fn next_first_cell<'a>(body: &mut impl Iterator<Item = Event<'a>>) -> Option<String> {
    body.find(is_a_row_start)?;
    Some(text_until(body, TagEnd::TableCell))
}

fn is_not_a_table_end(event: &Event<'_>) -> bool {
    *event != Event::End(TagEnd::Table)
}

fn is_a_row_start(event: &Event<'_>) -> bool {
    *event == Event::Start(Tag::TableRow)
}
