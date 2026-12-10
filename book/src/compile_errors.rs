use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use compile_outcomes::{Compilation, Dependency, Edition, Outcome, Outcomes, compile};
use expect_test::expect_file;

use super::{file_stem, sorted_files};

/// Every fixture, compiled once against the stable snapfit the book teaches, in its own folder of `CARGO_TARGET_TMPDIR`.
static OUTCOMES: LazyLock<Outcomes> = LazyLock::new(|| {
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("book_compile_errors");
    let compilation = Compilation::new(Edition::E2024, work_dir)
        .snippets_in(compile_errors_dir())
        .dependency(Dependency::path("snapfit", book_dir().join("../snapfit")))
        .lockfile(book_dir().join("../Cargo.lock"));
    compile(&compilation).unwrap_or_else(|errors| {
        panic!("the book's compile-error fixtures could not be compiled:\n{errors}")
    })
});

#[test]
fn compile_error_fixtures_fail_and_match_recorded_diagnostics() {
    let rustc = Rustc::compiling_the_fixtures();
    for rs_file in sorted_files(&compile_errors_dir(), "rs") {
        let name = file_stem(&rs_file);
        let form = recorded_form(&rs_file, &name);
        expect_file![recorded_path(&name, rustc)].assert_eq(&form);
    }
}

/// Which rustc compiles the fixtures, against the crates' `rust-version`.
#[derive(Clone, Copy)]
enum Rustc {
    Minimum,
    Newer,
}

impl Rustc {
    fn compiling_the_fixtures() -> Self {
        let minimum = rustc_version::Version::parse(env!("CARGO_PKG_RUST_VERSION"))
            .expect("the workspace's rust-version is a full release, such as 1.85.0");
        let rustc = rustc_version::version().expect(
            "rustc -vV must run and print its release to learn which rustc compiles the fixtures",
        );
        if (rustc.major, rustc.minor) == (minimum.major, minimum.minor) {
            Self::Minimum
        } else {
            Self::Newer
        }
    }
}

fn book_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn compile_errors_dir() -> PathBuf {
    book_dir().join("compile-errors")
}

/// `<name>.txt` records the pinned toolchain's words; `<name>.minimum.txt`, where it exists, the minimum rustc's.
fn recorded_path(name: &str, rustc: Rustc) -> PathBuf {
    let minimum = compile_errors_dir().join(format!("{name}.minimum.txt"));
    match rustc {
        Rustc::Minimum if minimum.exists() => minimum,
        Rustc::Minimum | Rustc::Newer => compile_errors_dir().join(format!("{name}.txt")),
    }
}

/// The fixture's errors as the book records them: rendered as a terminal shows them, with the fixture's path written alike on every platform.
fn recorded_form(rs_file: &Path, name: &str) -> String {
    let outcome = OUTCOMES
        .get(name)
        .unwrap_or_else(|| panic!("no outcome for book/compile-errors/{name}.rs"));
    assert!(
        outcome.is_failed(),
        "book compile-error fixture '{name}' unexpectedly compiled cleanly"
    );
    normalize(&rendered_errors(outcome), rs_file, name)
}

/// Every error as a terminal shows it, in the order rustc wrote them.
fn rendered_errors(outcome: &Outcome) -> String {
    outcome
        .errors()
        .iter()
        .map(|error| error.rendered.as_str())
        .collect()
}

fn normalize(rendered: &str, rs_file: &Path, name: &str) -> String {
    let rel_display = format!("book/compile-errors/{name}.rs");
    let raw_path = rs_file.to_string_lossy();
    let slash_path = raw_path.replace('\\', "/");
    let normalized = rendered
        .replace("\r\n", "\n")
        .replace(raw_path.as_ref(), &rel_display)
        .replace(&slash_path, &rel_display);

    let filtered: Vec<&str> = normalized
        .lines()
        .filter(|line| !line.contains("this error originates in the attribute macro"))
        .collect();
    format!("{}\n", filtered.join("\n").trim())
}
