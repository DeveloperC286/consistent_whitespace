use std::ffi::OsString;
use std::fmt::Write;
use std::io::IsTerminal;

use crate::ConsistencyMode;
use crate::evaluator::{ConsistentWhitespaceErrors, Format};

const RED_BOLD: &str = "\x1b[1;31m";
const RESET: &str = "\x1b[0m";

/// The escape sequences used to style the output, empty when colour is disabled.
struct Style {
    red_bold: &'static str,
    reset: &'static str,
}

impl Style {
    fn new(colour: bool) -> Self {
        if colour {
            Style {
                red_bold: RED_BOLD,
                reset: RESET,
            }
        } else {
            Style {
                red_bold: "",
                reset: "",
            }
        }
    }
}

/// Whether the pretty output should be colourised, only when standard output is a terminal and the NO_COLOR
/// environment variable is unset or empty (https://no-color.org).
pub(super) fn colour_enabled() -> bool {
    should_colour(
        std::env::var_os("NO_COLOR"),
        std::io::stdout().is_terminal(),
    )
}

pub(super) fn should_colour(no_color: Option<OsString>, stdout_is_terminal: bool) -> bool {
    stdout_is_terminal && no_color.is_none_or(|value| value.is_empty())
}

pub(super) fn report(
    errors: &ConsistentWhitespaceErrors,
    mode: &ConsistencyMode,
    colour: bool,
) -> String {
    let style = Style::new(colour);

    match mode {
        ConsistencyMode::WithinFiles => report_within_files(errors, &style),
        ConsistencyMode::AcrossFiles => report_across_files(errors, &style),
    }
}

fn report_within_files(errors: &ConsistentWhitespaceErrors, style: &Style) -> String {
    let Style { red_bold, reset } = style;
    let mut output = String::new();

    for error in &errors.errors {
        let _ = writeln!(
            output,
            "{red_bold}X{reset} {} - Inconsistent Formatting",
            error.path.display()
        );

        for line in &error.lines {
            let _ = writeln!(
                output,
                "    line {}: {}",
                line.line_number,
                format_name(&line.format)
            );
        }
    }

    let total_linting_errors: usize = errors.errors.iter().map(|error| error.lines.len()).sum();
    let _ = writeln!(
        output,
        "{red_bold}X{reset} Found {total_linting_errors} separate linting errors across {} files.",
        errors.errors.len()
    );

    output
}

fn report_across_files(errors: &ConsistentWhitespaceErrors, style: &Style) -> String {
    let Style { red_bold, reset } = style;
    let mut output = String::new();

    let _ = writeln!(
        output,
        "Files have inconsistent whitespace across the codebase:"
    );
    for error in &errors.errors {
        let _ = writeln!(
            output,
            "  {red_bold}X{reset} {}: Uses different whitespace than other files",
            error.path.display()
        );
    }
    let _ = writeln!(output);
    let _ = writeln!(
        output,
        "All files must use the same whitespace type (spaces or tabs) for consistency."
    );

    output
}

fn format_name(format: &Format) -> &'static str {
    match format {
        Format::Spaces => "Spaces",
        Format::Tabs => "Tabs",
        Format::Mixed => "Mixed",
        Format::None => "None",
    }
}
