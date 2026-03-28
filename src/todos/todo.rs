use time::OffsetDateTime;

use super::Error;
use crate::{
    cli::{EscCode, get_styled_text},
    datetime,
};

pub struct TodoInput {
    pub content: String,
    pub list_name: String,
}

impl TodoInput {
    pub fn new(content: &str, list_name: &str) -> Self {
        Self {
            content: content.to_string(),
            list_name: list_name.to_string(),
        }
    }
}

pub enum ListPrintMode {
    SHOW(String, usize),
    HIDE,
}

#[derive(Debug, Eq, PartialEq)]
pub struct Todo {
    id: u16,
    content: String,
    list_name: String,
    completed: bool,
    created_at: OffsetDateTime,
    updated_at: OffsetDateTime,
}

impl Ord for Todo {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.completed
            .cmp(&other.completed)
            .then(other.updated_at.cmp(&self.updated_at))
            .then(other.id.cmp(&self.id))
    }
}

impl PartialOrd for Todo {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Todo {
    pub fn new(id: u16, content: &str, list_name: &str, completed: bool) -> Todo {
        let now = datetime::now();
        Todo {
            id,
            content: content.to_string(),
            list_name: list_name.to_string(),
            completed,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn id(&self) -> u16 {
        self.id
    }

    pub fn toggle_completed(&mut self) -> bool {
        self.completed = !self.completed;
        self.updated_at = datetime::now();
        self.completed
    }

    pub fn unserialize(serialized_todo: &str, list_name: &str) -> Result<Todo, Error> {
        let mut parts = serialized_todo.splitn(5, '|').map(str::trim);
        let (Some(completed), Some(id), Some(created_at), Some(updated_at), Some(content)) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            return Err(Error::Unserialize(serialized_todo.to_string()));
        };

        let id = id.parse()?;
        let completed = completed.contains('x');
        let mut todo = Todo::new(id, content, list_name, completed);

        todo.created_at = datetime::parse(created_at)?;
        todo.updated_at = datetime::parse(updated_at)?;

        Ok(todo)
    }

    pub fn serialize(&self) -> Result<String, Error> {
        let created_at = datetime::to_string(self.created_at)?;
        let updated_at = datetime::to_string(self.updated_at)?;
        let completed = if self.completed { 'x' } else { ' ' };
        let padded_id = format!("{:0>5}", self.id); // pad by 4 zeroes
        Ok(format!(
            "[{}] | {} | {} | {} | {}",
            completed, padded_id, created_at, updated_at, self.content
        ))
    }

    pub fn to_pretty_string(
        &self,
        include_details: bool,
        list_mode: &ListPrintMode,
    ) -> Result<String, Error> {
        let completed = if self.completed {
            get_styled_text("✔", &[EscCode::FgColorGreen])
        } else {
            " ".to_string()
        };
        let (content, color) = if self.completed {
            (
                &get_styled_text(&self.content, &[EscCode::Strikethrough]),
                EscCode::FgColorGray,
            )
        } else {
            (&self.content, EscCode::FgColorBrightWhite)
        };

        let details = include_details
            .then(|| {
                let created_at = datetime::to_pretty_string(datetime::to_local(self.created_at)?)?;
                let updated_at = datetime::to_pretty_string(datetime::to_local(self.updated_at)?)?;

                let str = format!(
                    "\n{:>9} created: {} ◆ updated: {}\n",
                    "└", created_at, updated_at
                );
                Ok::<String, Error>(get_styled_text(&str, &[color, EscCode::Italic]))
            })
            .transpose()?
            .unwrap_or_default();

        let details_sep = include_details.then_some("┬").unwrap_or_default();

        let list_name = match list_mode {
            ListPrintMode::SHOW(selected_list, longest_list_name) => {
                let is_selected = *selected_list == self.list_name;
                let selected_color = if self.completed {
                    EscCode::FgColorGray
                } else if is_selected {
                    EscCode::FgColorCyan
                } else {
                    EscCode::FgColorWhite
                };
                let selected_indicator = is_selected.then_some("*").unwrap_or_default();
                let content = format!(
                    "{}{}{}",
                    selected_indicator, self.list_name, selected_indicator
                );
                let wrapper = get_styled_text("|", &[selected_color]);
                let width = longest_list_name + 2;
                Some(format!("{}{:^width$}{}", wrapper, content, wrapper))
            }
            ListPrintMode::HIDE => None,
        }
        .unwrap_or_default();

        let checkbox = format!("[{}]", completed);
        let todo_content = get_styled_text(
            &format!(
                "{:>2} {} {} {}{}",
                self.id, details_sep, list_name, content, details
            ),
            &[color],
        );
        Ok(format!("{} {}", checkbox, todo_content))
    }
}
