use crate::{
    app::{App, init},
    cli::{CommandMode, EscCode, IdSelector, InfoMode, get_cli_mode, get_styled_text},
    error::Error,
    todos::{DEFAULT_LIST, List, ListPrintMode, TodoInput, TodoToStore, TodosStore},
};

mod app;
mod cli;
mod config;
mod datetime;
mod error;
mod todos;

fn print_header(header_text: &str) {
    let header = format!(" {}:", header_text.to_ascii_uppercase());
    println!(
        "\n{}",
        get_styled_text(
            &format!("{:<20}", header),
            &[EscCode::BgColorBlue, EscCode::Bold]
        )
    );
}

fn print_todos(
    store: &TodosStore,
    include_details: bool,
    todo_list_mode: ListPrintMode,
) -> Result<(), Error> {
    if store.is_empty() {
        println!("   (no items yet)");
        return Ok(());
    }
    for todo in store.iter() {
        let todo_str = todo.to_pretty_string(include_details, &todo_list_mode);
        println!(" {}", todo_str?);
    }
    Ok(())
}

fn print_help(lists: &[List], selected_list: &str) {
    let other_lists_names = lists.iter().filter(|list| list.name != selected_list).fold(
        String::from("<new_list_name>"),
        |mut acc, list| {
            acc.push_str(", ");
            acc.push_str(list.name.as_str());
            acc
        },
    );

    let help_content = [
        format!(" <text>       add new todo item to '{}'", selected_list),
        format!(" -s <name>    switch to list ({})", other_lists_names),
        format!(" -d <id>      toggle item as done/undone"),
        format!(" -d <range>   toggle items in range (e.g. 2-5)"),
        format!(" -r <id>      remove item from the list"),
        format!(" -i           show extra info (details)"),
        format!(" -a           list all items from all lists"),
    ]
    .join("\n");

    let help = get_styled_text(&help_content, &[EscCode::FgColorCyan]);
    println!(
        "\n\n{}\n{}",
        get_styled_text(&format!("{:<20}", " How to use:"), &[EscCode::BgColorBlue]),
        help
    );
}

fn print_default_state(app: &App, store: &TodosStore) -> Result<(), Error> {
    print_header(app.selected_list());
    print_todos(store, false, ListPrintMode::HIDE)?;
    print_help(app.lists(), app.selected_list());
    Ok(())
}

fn run() -> Result<(), Error> {
    let mut app = init()?;
    let mode = get_cli_mode()?;
    let list_all_mode = matches!(mode, CommandMode::List(ref m) if m.is_all());

    // handle switch list command 1st to avoid re-creating store instance
    if let CommandMode::SwitchListFile(selected) = &mode {
        app.select_list(selected)?;
    }

    let (mut store, mut serializer) = app.read_todos(list_all_mode)?;

    match mode {
        CommandMode::List(list_mode) => {
            let header = if list_all_mode {
                "all todo lists"
            } else {
                app.selected_list()
            };
            let include_details = *list_mode.info_mode() == InfoMode::Enabled;
            print_header(header);
            let todo_list_mode = if list_all_mode {
                let longest_list_name = app
                    .lists()
                    .iter()
                    .map(|l| l.name.len())
                    .max()
                    .unwrap_or(DEFAULT_LIST.len());
                ListPrintMode::SHOW(app.selected_list().to_string(), longest_list_name)
            } else {
                ListPrintMode::HIDE
            };
            print_todos(&store, include_details, todo_list_mode)?;
            print_help(app.lists(), app.selected_list());
            return Ok(());
        }
        CommandMode::Add(content) => {
            store.add(TodoToStore::New(TodoInput::new(
                &content,
                app.selected_list(),
            )));
            store.sort();
        }
        CommandMode::SwitchDone(IdSelector::Equal(id)) => {
            store.find(id)?.toggle_completed();
        }
        CommandMode::SwitchDone(IdSelector::Range((min, max))) => {
            store.toggle_range(min, max);
        }
        CommandMode::Delete(id) => {
            store.delete(id)?;
        }
        CommandMode::SwitchListFile(_) => {} // already handled above
    }

    serializer.write(&store)?;
    print_default_state(&app, &store)?;
    Ok(())
}

fn main() {
    match run() {
        Ok(_) => (),
        Err(err) => eprintln!("{}", err),
    };
}
