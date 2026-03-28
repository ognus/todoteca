use std::{
    fmt::{self},
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, BufWriter, Seek, Write},
    path::PathBuf,
};

use crate::todos::DEFAULT_LIST;

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Malformed,
    Unsupported(String),
}

impl From<io::Error> for Error {
    fn from(err: io::Error) -> Self {
        Error::Io(err)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(err) => write!(f, "File reading/writing error: {}", err),
            Error::Malformed => write!(f, "config file malformed"),
            Error::Unsupported(option) => write!(f, "config option {} not supported", option),
        }
    }
}

pub struct Config {
    pub selected_list: String,
}

impl Config {
    pub fn new() -> Config {
        Self {
            selected_list: DEFAULT_LIST.to_string(),
        }
    }

    pub fn serialize(&self) -> String {
        format!("list={}\n", self.selected_list)
    }
}

pub struct ConfigManager {
    file: File,
}

impl ConfigManager {
    pub fn new(file_path: &PathBuf) -> Result<ConfigManager, Error> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(file_path)?;
        Ok(Self { file })
    }

    pub fn read(&mut self) -> Result<Config, Error> {
        self.file.rewind()?;
        let reader = BufReader::new(&self.file);
        let lines: Vec<String> = reader.lines().collect::<Result<Vec<_>, _>>()?;

        let mut config = Config::new();

        for line in lines {
            let mut parts = line.split('=').map(str::trim);
            let (Some(key), Some(value)) = (parts.next(), parts.next()) else {
                return Err(Error::Malformed);
            };
            match key {
                "list" => config.selected_list = value.to_string(),
                option => return Err(Error::Unsupported(option.to_string())),
            };
        }

        Ok(config)
    }

    pub fn write(&mut self, config: &Config) -> Result<(), Error> {
        self.file.rewind()?;
        self.file.set_len(0)?;
        let mut writer: BufWriter<&File> = BufWriter::new(&self.file);
        writer.write_all(config.serialize().as_bytes())?;
        Ok(())
    }
}
