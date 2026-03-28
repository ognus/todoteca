use std::{fs::read_dir, path::PathBuf};

use super::Error;

pub const DEFAULT_LIST: &'static str = "default";

#[derive(Debug, Eq, PartialEq)]
pub struct List {
    pub name: String,
    pub path: PathBuf,
}

fn get_list_path(list_name: &str, lists_dir: &PathBuf, list_ext: &str) -> PathBuf {
    let mut list_file = lists_dir.join(list_name);
    list_file.set_extension(list_ext);
    list_file
}

fn read_lists(lists_dir: &PathBuf, list_ext: &str) -> Result<Vec<List>, Error> {
    let mut lists = read_dir(lists_dir)?
        .filter_map(|entry| {
            let path = entry.ok()?.path();

            if path.extension()?.to_string_lossy() != list_ext {
                return None;
            }

            path.file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .map(|name| List { name, path })
        })
        .collect::<Vec<_>>();

    if lists.is_empty() {
        let name = DEFAULT_LIST.to_string();
        let path = get_list_path(&name, lists_dir, list_ext);
        lists.push(List { name, path });
    }

    Ok(lists)
}

pub struct ListsManager {
    lists_dir: PathBuf,
    list_ext: String,
    lists: Vec<List>,
}

impl ListsManager {
    pub fn new(lists_dir: &PathBuf, list_ext: &str) -> Result<ListsManager, Error> {
        let lists = read_lists(lists_dir, list_ext)?;
        Ok(ListsManager {
            lists_dir: lists_dir.clone(),
            list_ext: list_ext.to_string(),
            lists,
        })
    }

    pub fn lists(&self) -> &[List] {
        self.lists.as_slice()
    }

    pub fn add(&mut self, list_name: &str) {
        if !self.contains(list_name) {
            let new_list = self.create_list(list_name);
            self.lists.push(new_list);
        }
    }

    pub fn contains(&self, list_name: &str) -> bool {
        self.lists.iter().any(|l| l.name == list_name)
    }

    pub fn create_list(&self, list_name: &str) -> List {
        List {
            name: list_name.to_string(),
            path: get_list_path(list_name, &self.lists_dir, &self.list_ext),
        }
    }
}
