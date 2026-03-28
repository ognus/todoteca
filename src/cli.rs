use std::{env, fmt, num::ParseIntError};

#[derive(Debug)]
pub enum IdSelector {
    Equal(u16),
    Range((u16, u16)),
}

#[derive(Debug, Eq, PartialEq)]
pub enum InfoMode {
    Enabled,
    Disabled,
}

#[derive(Debug)]
pub enum ListMode {
    All(InfoMode),
    Selected(InfoMode),
}

impl ListMode {
    pub fn is_all(&self) -> bool {
        matches!(self, ListMode::All(_))
    }

    pub fn info_mode(&self) -> &InfoMode {
        match self {
            ListMode::All(m) | ListMode::Selected(m) => m,
        }
    }
}

#[derive(Debug)]
pub enum CommandMode {
    List(ListMode),
    Add(String),
    SwitchDone(IdSelector),
    SwitchListFile(String),
    Delete(u16),
}

#[derive(Debug)]
pub enum Error {
    MissingCommandParam,
    WrongCommand(String),
    ParseInt(ParseIntError),
}

impl From<ParseIntError> for Error {
    fn from(err: ParseIntError) -> Self {
        Error::ParseInt(err)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::MissingCommandParam => write!(f, "command parameter is required"),
            Error::WrongCommand(comm) => write!(f, "command '{}' does not exist", comm),
            Error::ParseInt(err) => write!(f, "error parsing todo id: {}", err),
        }
    }
}

#[repr(u8)]
#[derive(Copy, Clone)]
pub enum EscCode {
    FgColorCyan,
    FgColorGray,
    FgColorWhite,
    FgColorGreen,
    FgColorBrightWhite,
    BgColorBlue,
    BgColorCyan,
    Bold,
    Italic,
    Strikethrough,
}

impl EscCode {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Bold => "1",
            Self::Italic => "3",
            Self::Strikethrough => "9",
            Self::FgColorGreen => "32",
            Self::FgColorCyan => "36",
            Self::FgColorWhite => "37",
            Self::BgColorBlue => "44",
            Self::BgColorCyan => "46",
            Self::FgColorGray => "90",
            Self::FgColorBrightWhite => "97",
        }
    }
}

pub fn get_cli_mode() -> Result<CommandMode, Error> {
    let mut args = env::args().skip(1);

    let first = match args.next() {
        None => return Ok(CommandMode::List(ListMode::Selected(InfoMode::Disabled))),
        Some(arg) => arg,
    };

    match first.as_str() {
        "-i" => Ok(CommandMode::List(ListMode::Selected(InfoMode::Enabled))),
        "-a" => Ok(CommandMode::List(ListMode::All(InfoMode::Disabled))),
        "-ai" | "-ia" => Ok(CommandMode::List(ListMode::All(InfoMode::Enabled))),
        "-d" => {
            let param = args.next().ok_or(Error::MissingCommandParam)?;
            if param.contains('-') {
                let mut range_parts = param.split('-');
                let (Some(min), Some(max)) = (range_parts.next(), range_parts.next()) else {
                    return Err(Error::MissingCommandParam);
                };
                let range: (u16, u16) = (min.parse()?, max.parse()?);
                Ok(CommandMode::SwitchDone(IdSelector::Range(range)))
            } else {
                let id: u16 = param.parse()?;
                Ok(CommandMode::SwitchDone(IdSelector::Equal(id)))
            }
        }
        "-r" => {
            let id = args.next().ok_or(Error::MissingCommandParam)?.parse()?;
            Ok(CommandMode::Delete(id))
        }
        "-s" => {
            let list_name = args.next().ok_or(Error::MissingCommandParam)?;
            Ok(CommandMode::SwitchListFile(list_name))
        }
        arg if arg.starts_with('-') => Err(Error::WrongCommand(arg.to_string())),
        content => {
            let remaining = args.collect::<Vec<_>>().join(" ");
            let full_content = if remaining.is_empty() {
                content.to_string()
            } else {
                format!("{} {}", content, remaining)
            };
            Ok(CommandMode::Add(full_content))
        }
    }
}

pub fn get_styled_text(input: &str, styles: &[EscCode]) -> String {
    if styles.is_empty() {
        return input.to_string();
    }
    let s = styles
        .iter()
        .map(|code| code.as_str())
        .collect::<Vec<_>>()
        .join(";");

    let reset_replacement = format!("\x1b[0m\x1b[{}m", s);
    let processed_input = input.replace("\x1b[0m", &reset_replacement);

    format!("\x1b[{}m{}\x1b[0m", s, processed_input)
}
