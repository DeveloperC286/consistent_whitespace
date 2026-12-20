use clap::ValueEnum;

#[derive(Clone, Debug, PartialEq, ValueEnum)]
pub enum Output {
    /// Print nothing, only set the exit code.
    Quiet,
    /// Auto-detect GitHub Actions via the GITHUB_ACTIONS environment variable,
    /// using the GitHub Actions format when detected and the pretty format otherwise.
    Default,
    /// Force a human readable output format, colourised when standard output is a terminal
    /// and the NO_COLOR environment variable is unset or empty.
    Pretty,
    /// Force the GitHub Actions workflow command output format.
    #[value(name = "github")]
    GitHub,
}

#[derive(Debug, PartialEq)]
pub enum ResolvedOutput {
    Quiet,
    Pretty,
    GitHub,
}

impl Output {
    pub fn resolve(&self) -> ResolvedOutput {
        match self {
            Output::Quiet => ResolvedOutput::Quiet,
            Output::Pretty => ResolvedOutput::Pretty,
            Output::GitHub => ResolvedOutput::GitHub,
            Output::Default => {
                if std::env::var("GITHUB_ACTIONS").is_ok() {
                    ResolvedOutput::GitHub
                } else {
                    ResolvedOutput::Pretty
                }
            }
        }
    }
}
