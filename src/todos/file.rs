use std::{
    fmt::Debug,
    fs::{File, OpenOptions},
    io::{BufRead, BufReader, BufWriter, Seek, Write},
};

use crate::todos::list::List;

use super::{Error, Todo, TodoToStore, TodosStore};

#[derive(Debug)]
pub struct TodoFileManager {
    file: File,
    list_name: String,
}

impl TodoFileManager {
    pub fn new(list: &List) -> Result<TodoFileManager, Error> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(&list.path)?;
        Ok(TodoFileManager {
            file,
            list_name: list.name.to_string(),
        })
    }

    pub fn read(&mut self, store: &mut TodosStore) -> Result<(), Error> {
        self.file.rewind()?;
        let reader = BufReader::new(&self.file);
        for line in reader.lines() {
            let line = line?;
            let todo = Todo::unserialize(&line, &self.list_name)?;
            store.add(TodoToStore::Saved(todo));
        }
        Ok(())
    }

    pub fn write(&mut self, store: &TodosStore) -> Result<(), Error> {
        self.file.rewind()?;
        self.file.set_len(0)?;
        let mut writer: BufWriter<&File> = BufWriter::new(&self.file);

        for todo in store.iter() {
            let todo_str = todo.serialize()?;
            writeln!(writer, "{}", todo_str)?;
        }
        Ok(())
    }
}
