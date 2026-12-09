use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::markdown::{first_cells_of_first_table, numbered_item_openings, section};
use super::sorted_files;

const PROBLEMS_HEADING: &str = "What we found";
const ANSWERS_HEADING: &str = "Which problem this solves";

#[test]
fn every_named_problem_is_answered_and_every_answer_names_one() {
    let pages = read_chapters();
    let named = bold_names_under(&pages, PROBLEMS_HEADING);
    let answered = bold_names_under(&pages, ANSWERS_HEADING);

    assert!(
        !named.is_empty(),
        "no chapter names a problem under \"{PROBLEMS_HEADING}\""
    );
    let unanswered: Vec<&String> = named.difference(&answered).collect();
    let unknown: Vec<&String> = answered.difference(&named).collect();
    assert!(
        unanswered.is_empty(),
        "these problems are never answered under \"{ANSWERS_HEADING}\": {unanswered:?}"
    );
    assert!(
        unknown.is_empty(),
        "these answers name no problem of Part 1: {unknown:?}"
    );
}

#[test]
fn the_problem_table_lists_every_named_problem() {
    let pages = read_chapters();
    let named = bold_names_under(&pages, PROBLEMS_HEADING);
    let tabled: BTreeSet<String> = pages
        .iter()
        .map(String::as_str)
        .flat_map(first_cells_under_answers)
        .filter(|cell| is_not_empty(cell))
        .collect();
    assert_eq!(
        tabled, named,
        "the table under \"{ANSWERS_HEADING}\" must list exactly the problems Part 1 names"
    );
}

fn read_chapters() -> Vec<String> {
    let chapters_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("chapters");
    sorted_files(&chapters_dir, "md")
        .into_iter()
        .map(read_chapter)
        .collect()
}

fn read_chapter(path: PathBuf) -> String {
    fs::read_to_string(path).expect("failed to read a chapter")
}

/// The bold names that open the numbered items of every section with this heading, a final full stop left out, so that `1. **Duplicated resources.** ...` and `1. **Duplicated resources** (...)` both name `Duplicated resources`.
fn bold_names_under(pages: &[String], heading: &str) -> BTreeSet<String> {
    pages
        .iter()
        .flat_map(|page| bold_openings_under(page, heading))
        .map(without_final_full_stop)
        .collect()
}

fn bold_openings_under(page: &str, heading: &str) -> Vec<String> {
    numbered_item_openings(section(page, heading))
}

fn without_final_full_stop(name: String) -> String {
    name.trim_end_matches('.').to_string()
}

/// `| Duplicated resources | ... |`, in the first table under the answers, names `Duplicated resources`.
fn first_cells_under_answers(page: &str) -> Vec<String> {
    first_cells_of_first_table(section(page, ANSWERS_HEADING))
}

fn is_not_empty(cell: &str) -> bool {
    !cell.trim().is_empty()
}
