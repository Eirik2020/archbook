//! End-to-end tests of the `archbook` binary, run by trycmd.
//!
//! Each case in `tests/cmd/` runs the built binary. A `.trycmd` file is a
//! session of commands with their expected output; when a `.out/` folder
//! sits next to it, the session runs in a copy of its `.in/` crate, and the
//! files in `.out/` are compared with the files the session leaves. A
//! `.toml` file is one command, with its output in `.stdout` and `.stderr`.
//!
//! `TRYCMD=overwrite cargo test --test cli` rewrites the expected output.

#[test]
fn cli() {
    trycmd::TestCases::new()
        .case("tests/cmd/*.trycmd")
        .case("tests/cmd/*.toml");
}
