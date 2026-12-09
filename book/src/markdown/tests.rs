use rstest::rstest;

use super::*;

#[rstest]
#[case::backticks("text\n\n```example\nname: a\n```\n", 3, "example", "name: a\n")]
#[case::tildes("text\n\n~~~example\nname: a\n~~~\n", 3, "example", "name: a\n")]
#[case::inside_a_list(
    "1. item\n\n   ```example\n   name: a\n   ```\n",
    3,
    "example",
    "name: a\n"
)]
#[case::inside_a_quote("> ```example\n> name: a\n> ```\n", 1, "example", "name: a\n")]
#[case::a_longer_fence_holding_a_shorter_one(
    "````markdown\n```rust\n```\n````\n",
    1,
    "markdown",
    "```rust\n```\n"
)]
#[case::an_info_string_of_several_words(
    "```rust ignore\nfn main() {}\n```\n",
    1,
    "rust",
    "fn main() {}\n"
)]
fn a_fence_is_read_with_its_line_language_and_body(
    #[case] text: &str,
    #[case] line: usize,
    #[case] language: &str,
    #[case] body: &str,
) {
    let found = fences(text);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, line);
    assert_eq!(found[0].language(), language);
    assert_eq!(found[0].body, body);
}

#[test]
fn an_indented_code_block_is_not_a_fence() {
    assert!(fences("text\n\n    fn main() {}\n").is_empty());
}

#[rstest]
#[case::atx("# Title\n", HeadingLevel::H1, "Title")]
#[case::inside_a_list_item("- ## Inner\n", HeadingLevel::H2, "Inner")]
#[case::setext("Title\n=====\n", HeadingLevel::H1, "Title")]
#[case::with_inline_code("## Using `new()`\n", HeadingLevel::H2, "Using new()")]
#[case::wrapped_over_two_lines(
    "Part 1:\nthe problem\n---\n",
    HeadingLevel::H2,
    "Part 1: the problem"
)]
fn a_heading_is_read_with_its_level_and_text(
    #[case] text: &str,
    #[case] level: HeadingLevel,
    #[case] heading_text: &str,
) {
    let found = headings(text);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].level, level);
    assert_eq!(found[0].text, heading_text);
}

#[rstest]
#[case::backticks("```markdown\n# Not a heading\n```\n")]
#[case::tildes("~~~markdown\n# Not a heading\n~~~\n")]
fn a_heading_inside_a_fence_is_not_a_heading(#[case] text: &str) {
    assert!(headings(text).is_empty());
}

#[rstest]
#[case::up_to_the_next_level_2_heading("## Part 1: x\n[a](a.md)\n### Sub\n[b](b.md)\n## Part 2\n[c](c.md)\n", &["a.md", "b.md"])]
#[case::not_up_to_a_level_1_heading("## Part 1: x\n[a](a.md)\n# Title\n[b](b.md)\n", &["a.md", "b.md"])]
#[case::up_to_the_end("## Part 1: x\n[a](a.md)\n", &["a.md"])]
#[case::only_the_first_matching_heading("## Part 1: x\n[a](a.md)\n## Other\n## Part 1: y\n[b](b.md)\n", &["a.md"])]
#[case::not_a_level_3_heading("### Part 1: x\n[a](a.md)\n", &[])]
#[case::no_matching_heading("## Other\n[a](a.md)\n", &[])]
#[case::not_a_heading_inside_a_fence("```markdown\n## Part 1: x\n```\n[a](a.md)\n", &[])]
fn a_section_holds_the_links_under_its_heading(#[case] text: &str, #[case] targets: &[&str]) {
    let found: Vec<String> = link_targets(section(text, "Part 1:")).collect();
    assert_eq!(found, targets);
}

#[rstest]
#[case::tight("1. **One.** a\n2. **Two** (b)\n", &["One.", "Two"])]
#[case::loose("1. **One.** a\n\n2. **Two.** b\n", &["One.", "Two."])]
#[case::wrapped_over_two_lines("1. **Duplicated\n   resources.** a\n", &["Duplicated resources."])]
#[case::not_a_bulleted_list("- **One.** a\n", &[])]
#[case::not_bold_later_in_the_item("1. One **two**\n", &[])]
#[case::a_numbered_list_nested_in_a_bulleted_one("- a\n  1. **One.** b\n", &["One."])]
#[case::not_a_bulleted_list_nested_in_a_numbered_one("1. **One.** a\n   - **Two.** b\n", &["One."])]
fn a_numbered_item_opening_is_its_bold_text(#[case] text: &str, #[case] openings: &[&str]) {
    assert_eq!(numbered_item_openings(events(text)), openings);
}

#[rstest]
#[case::body_rows("| A | B |\n| :--- | :--- |\n| One | x |\n| `Two` | y |\n", &["One", "Two"])]
#[case::only_the_first_table("| A |\n| --- |\n| One |\n\ntext\n\n| A |\n| --- |\n| Two |\n", &["One"])]
#[case::an_empty_cell("| A | B |\n| --- | --- |\n|  | x |\n", &[""])]
#[case::no_table("text\n", &[])]
fn the_first_cells_are_read_from_the_body_of_the_first_table(
    #[case] text: &str,
    #[case] cells: &[&str],
) {
    assert_eq!(first_cells_of_first_table(events(text)), cells);
}
