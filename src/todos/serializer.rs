use std::fmt::Debug;

use crate::todos::{file::TodoFileManager, list::List};

use super::{Error, TodosStore};

#[derive(Debug)]
pub struct TodosSerializer {
    managers: Box<[TodoFileManager]>,
}

impl TodosSerializer {
    pub fn new(lists: &[List]) -> Result<TodosSerializer, Error> {
        let managers = lists
            .iter()
            .map(|list| TodoFileManager::new(list))
            .collect::<Result<Vec<TodoFileManager>, Error>>()?;
        Ok(TodosSerializer {
            managers: managers.into_boxed_slice(),
        })
    }

    pub fn read(&mut self, store: &mut TodosStore) -> Result<(), Error> {
        for manager in &mut self.managers {
            manager.read(store)?;
        }
        Ok(())
    }

    pub fn write(&mut self, store: &TodosStore) -> Result<(), Error> {
        for manager in &mut self.managers {
            manager.write(store)?;
        }
        Ok(())
    }
}
