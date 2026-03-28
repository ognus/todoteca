# todoteca

Minimal command-line todo app written in Rust.

This project is a small Rust learning exercise and was fully hand-coded without using AI. It intentionally keeps dependencies to a minimum, using almost no third-party crates, and stores todo data in a human-readable plain text format instead of a database or opaque binary files.

## Install

```bash
cargo install --path .
```

## Usage

### `tt`

Show todo items from the currently selected list.

Example:

```bash
tt
```

### `tt <text>`

Add a new todo item to the currently selected list.

Example:

```bash
tt buy milk
```

### `tt -d <id>`

Toggle one todo item between done and not done.

Example:

```bash
tt -d 1
```

### `tt -d <start-end>`

Toggle a range of todo items at once.

Example:

```bash
tt -d 2-5
```

### `tt -r <id>`

Remove one todo item from the current list.

Example:

```bash
tt -r 1
```

### `tt -s <name>`

Switch to another list. If the list does not exist yet, it is created automatically.

Example:

```bash
tt -s work
```

### `tt -a`

Show todo items from all lists.

Example:

```bash
tt -a
```

### `tt -i`

Show the current list with extra details, including timestamps.

Example:

```bash
tt -i
```

### `tt -ai`

Show all lists with extra details.

Example:

```bash
tt -ai
```

## Data

Todo data is stored in:

```bash
~/.todoteca/
```

This directory contains:

- `config` for the selected list
- `lists/*.list` for todo items

Files are stored in a human-readable plain text format.

Example todo entry:

```text
[ ] | 00001 | 2026-03-28 10:15:00 +00:00 | 2026-03-28 10:15:00 +00:00 | buy milk
```
