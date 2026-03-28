use super::{Error, Todo, TodoInput};

pub enum TodoToStore {
    New(TodoInput),
    Saved(Todo),
}

#[derive(Debug, Default)]
pub struct TodosStore {
    todos: Vec<Todo>,
    last_todo_id: u16,
}

impl TodosStore {
    pub fn add(&mut self, to_store: TodoToStore) {
        let todo = match to_store {
            TodoToStore::Saved(todo) => todo,
            TodoToStore::New(input) => Todo::new(
                self.last_todo_id + 1,
                &input.content,
                &input.list_name,
                false,
            ),
        };

        if todo.id() > self.last_todo_id {
            self.last_todo_id = todo.id();
        }

        self.todos.push(todo);
    }

    pub fn is_empty(&self) -> bool {
        self.todos.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Todo> {
        self.todos.iter()
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, Todo> {
        self.todos.iter_mut()
    }

    pub fn find(&mut self, id: u16) -> Result<&mut Todo, Error> {
        self.iter_mut()
            .find(|t| t.id() == id)
            .ok_or(Error::NotFound(id))
    }

    pub fn delete(&mut self, id: u16) -> Result<(), Error> {
        let index = self
            .todos
            .iter()
            .position(|t| t.id() == id)
            .ok_or(Error::NotFound(id))?;
        self.todos.remove(index);
        Ok(())
    }

    pub fn toggle_range(&mut self, min: u16, max: u16) {
        for todo in self.iter_mut() {
            if todo.id() >= min && todo.id() <= max {
                todo.toggle_completed();
            }
        }
    }

    pub fn sort(&mut self) {
        self.todos.sort();
    }
}
