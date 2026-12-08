# Unreleased chapters

This chapter was written for `v0.1.0` but covers an API that ships only behind snapfit's `unstable` feature, so it is not part of the `0.2`, `0.3` and `0.4` editions of the book and is not built or checked by `cargo xtask book-check`:

1. `chapters/08-asynchronous-containers.md`, with `examples/ch08_async_container.rs` and `expected/ch08_async_container.txt`.

When async containers are stabilised (see [What ships in each version](../../docs/SPEC.md#0-what-ships-in-each-version)):

1. move the chapter back into `book/chapters/` as a Part 3 chapter and renumber the chapters after it;
2. move the example and expected output back into `book/examples/` and `book/expected/`;
3. link the chapter from `book/chapters/README.md` and `book/BOOK.md`;
4. update the cheat sheet and "What this version supports";
5. rewrite the chapter in the book's teaching voice, as `book/BOOK.md` describes, closing with "Which problem this solves" and "Remember";
6. run `cargo xtask book-check` and re-record any changed output.
