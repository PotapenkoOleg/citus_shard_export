use crate::clap_parser::clap_parser::Cli;
use std::fmt;

pub struct Settings {
    output_file: String,
    timeout_in_seconds: u64,
}

impl Settings {
    pub fn from_args(cli: &Cli) -> Self {
        let output_file = cli.output_file.clone();
        let timeout_in_seconds = cli.timeout_in_seconds;

        Settings {
            output_file,
            timeout_in_seconds,
        }
    }

    // region Getters
    pub fn get_output_file_as_ref(&self) -> &String {
        &self.output_file
    }

    pub fn get_timeout_in_seconds(&self) -> u64 {
        self.timeout_in_seconds
    }
    // endregion
}

impl fmt::Display for Settings {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "Output file name: <{}>", self.output_file)?;
        write!(f, "Timeout in seconds: <{}>", self.timeout_in_seconds)?;
        Ok(())
    }
}
