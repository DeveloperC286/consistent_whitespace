use std::ffi::OsString;
use std::path::PathBuf;

use super::github::report;
use super::pretty;
use crate::ConsistencyMode;
use crate::evaluator::{ConsistentWhitespaceError, ConsistentWhitespaceErrors, Format, LineState};

fn build_errors(files: &[(&str, &[(usize, Format)])]) -> ConsistentWhitespaceErrors {
    let errors = files
        .iter()
        .map(|(path, lines)| ConsistentWhitespaceError {
            path: PathBuf::from(path),
            lines: lines
                .iter()
                .map(|(line_number, format)| LineState {
                    line_number: *line_number,
                    format: format.clone(),
                })
                .collect(),
        })
        .collect();

    ConsistentWhitespaceErrors { errors }
}

#[test]
fn within_files_mixed_file() {
    // Given
    let errors = build_errors(&[(
        "src/main.rs",
        &[(1, Format::None), (2, Format::Spaces), (3, Format::Tabs)],
    )]);

    // When
    let output = report(&errors, &ConsistencyMode::WithinFiles);

    // Then
    insta::assert_snapshot!(output);
}

#[test]
fn across_files_single_file() {
    // Given
    let errors = build_errors(&[(
        "src/tabs.txt",
        &[(1, Format::None), (2, Format::Tabs), (3, Format::Tabs)],
    )]);

    // When
    let output = report(&errors, &ConsistencyMode::AcrossFiles);

    // Then
    insta::assert_snapshot!(output);
}

#[test]
fn across_files_multiple_files() {
    // Given
    let errors = build_errors(&[
        ("src/tabs.txt", &[(1, Format::Tabs), (2, Format::Tabs)]),
        ("src/mixed.txt", &[(1, Format::Spaces), (2, Format::Mixed)]),
    ]);

    // When
    let output = report(&errors, &ConsistencyMode::AcrossFiles);

    // Then
    insta::assert_snapshot!(output);
}

#[test]
fn pretty_within_files_without_colour() {
    // Given
    let errors = build_errors(&[(
        "src/main.rs",
        &[(1, Format::None), (2, Format::Spaces), (3, Format::Tabs)],
    )]);

    // When
    let output = pretty::report(&errors, &ConsistencyMode::WithinFiles, false);

    // Then
    assert!(!output.contains('\x1b'));
    insta::assert_snapshot!(output);
}

#[test]
fn pretty_across_files_without_colour() {
    // Given
    let errors = build_errors(&[
        ("src/tabs.txt", &[(1, Format::Tabs), (2, Format::Tabs)]),
        ("src/mixed.txt", &[(1, Format::Spaces), (2, Format::Mixed)]),
    ]);

    // When
    let output = pretty::report(&errors, &ConsistencyMode::AcrossFiles, false);

    // Then
    assert!(!output.contains('\x1b'));
    insta::assert_snapshot!(output);
}

#[test]
fn pretty_within_files_with_colour() {
    // Given
    let errors = build_errors(&[("src/main.rs", &[(1, Format::Tabs)])]);

    // When
    let output = pretty::report(&errors, &ConsistencyMode::WithinFiles, true);

    // Then
    assert!(output.starts_with("\x1b[1;31mX\x1b[0m src/main.rs"));
}

#[test]
fn colour_enabled_on_terminal_without_no_color() {
    assert!(pretty::should_colour(None, true));
}

#[test]
fn colour_enabled_on_terminal_with_empty_no_color() {
    assert!(pretty::should_colour(Some(OsString::new()), true));
}

#[test]
fn colour_disabled_on_terminal_with_no_color() {
    assert!(!pretty::should_colour(Some(OsString::from("1")), true));
}

#[test]
fn colour_disabled_when_not_a_terminal() {
    assert!(!pretty::should_colour(None, false));
}
