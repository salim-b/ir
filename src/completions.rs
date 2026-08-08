use std::io;

use clap_complete::{generate, Generator, Shell};
use clap_complete_nushell::Nushell;

use crate::cli::{self, CompletionShell};

pub(crate) fn cmd_completions(shell: CompletionShell) {
    match shell {
        CompletionShell::Bash => generate_completions(Shell::Bash),
        CompletionShell::Elvish => generate_completions(Shell::Elvish),
        CompletionShell::Fish => generate_completions(Shell::Fish),
        CompletionShell::Nushell => generate_completions(Nushell),
        CompletionShell::PowerShell => generate_completions(Shell::PowerShell),
        CompletionShell::Zsh => generate_completions(Shell::Zsh),
    }
}

fn generate_completions<G: Generator>(generator: G) {
    let mut command = cli::root();
    let name = command.get_name().to_string();
    generate(generator, &mut command, name, &mut io::stdout());
}
