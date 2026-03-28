use std::{
    env,
    fs::{self},
    io,
    path::PathBuf,
};

use crate::{
    config::{Config, ConfigManager},
    error::Error,
    todos::{List, ListsManager, TodosSerializer, TodosStore},
};

pub struct App {
    config: Config,
    config_manager: ConfigManager,
    lists_manager: ListsManager,
}

impl App {
    const NAME: &'static str = "todoteca";
    const LISTS_DIR_NAME: &'static str = "lists";
    pub const LIST_FILE_EXT: &'static str = "list";
    const CONFIG_FILE_NAME: &'static str = "config";

    fn new(lists_dir: PathBuf, config_file: PathBuf) -> Result<App, Error> {
        let mut config_manager = ConfigManager::new(&config_file)?;
        let config = config_manager.read()?;
        let lists_manager = ListsManager::new(&lists_dir, App::LIST_FILE_EXT)?;

        Ok(App {
            config,
            config_manager,
            lists_manager,
        })
    }

    pub fn select_list(&mut self, list_name: &str) -> Result<(), Error> {
        self.config.selected_list = list_name.to_string();
        self.lists_manager.add(&list_name);
        Ok(self.config_manager.write(&self.config)?)
    }

    pub fn selected_list(&self) -> &str {
        self.config.selected_list.as_str()
    }

    pub fn lists(&self) -> &[List] {
        self.lists_manager.lists()
    }

    pub fn read_todos(&self, read_all: bool) -> Result<(TodosStore, TodosSerializer), Error> {
        let lists = if read_all {
            self.lists()
        } else {
            &[self.lists_manager.create_list(self.selected_list())]
        };

        let mut serializer = TodosSerializer::new(&lists)?;
        let mut store = TodosStore::default();
        serializer.read(&mut store)?;
        store.sort();

        Ok((store, serializer))
    }
}

fn home_dir() -> Result<PathBuf, io::Error> {
    env::home_dir().ok_or(io::Error::new(
        io::ErrorKind::NotFound,
        "user's home dir not found",
    ))
}

pub fn init() -> Result<App, Error> {
    let home = home_dir()?;
    let root_dir = home.join(format!(".{}", App::NAME));
    let lists_dir = root_dir.join(App::LISTS_DIR_NAME);
    let config_file = root_dir.join(App::CONFIG_FILE_NAME);

    fs::create_dir_all(&lists_dir)?;

    App::new(lists_dir, config_file)
}
