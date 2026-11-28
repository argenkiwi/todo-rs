# Program Specifications

This program is a command-line todo list built as an [anda](https://github.com/argenkiwi/anda) graph. It demonstrates a graph driven by command-line arguments, side effects on a file, and explicit error paths.

## Usage

```
todo                      # same as `todo list`
todo list
todo add <text...>
todo edit <n> <text...>
todo delete <n>
```

- Todos are stored in a plain-text file, one todo per line: `$TODO_FILE` if set, otherwise `todo.txt` in the current directory. A missing file is an empty list.
- Each todo is identified by its line number, starting at 1. Deleting a todo renumbers the ones after it.
- The words after `add` / `edit <n>` are joined with single spaces. Text that is empty, or that spans several lines, is rejected.
- The program exits with status 0 when it ends on a `Done` outcome, and 1 otherwise.

## Nodes

### Parse
- Initial node of the application.
- Reads the command-line arguments and stores the verb, number and text in the shared state.
- If the arguments are valid, it transitions to `LOAD`.
- If they are invalid (unknown verb, missing or non-positive number, missing or multi-line text, unexpected extra arguments), it displays an error and the usage, and terminates.

### Load
- Reads the todo list from the file.
- If reading succeeds, it transitions to `DISPATCH`.
- If reading fails, it displays the error and terminates.

### Dispatch
- Routes on the parsed verb: transitions to `LIST`, `ADD`, `EDIT` or `DELETE`.

### List
- Displays every todo as `<n>. <text>`, or `No todos.` when the list is empty, and terminates.

### Add
- Appends the text as a new todo and transitions to `SAVE`.

### Edit
- If a todo with the given number exists, it replaces its text and transitions to `SAVE`.
- Otherwise it displays an error and terminates.

### Delete
- If a todo with the given number exists, it removes it and transitions to `SAVE`.
- Otherwise it displays an error and terminates.

### Save
- Writes the todo list back to the file.
- If writing succeeds, it transitions to `REPORT`.
- If writing fails, it displays the error and terminates.

### Report
- Displays what was changed (e.g. `Added #3: buy milk`) and terminates.
- Changes are only reported after they've been saved.

## Shared State

The shared state consists of:
- `args`: The command-line arguments, excluding the program name.
- `verb`: The command to run (`list`, `add`, `edit` or `delete`).
- `number`: The todo number given to `edit` / `delete`.
- `text`: The todo text given to `add` / `edit`.
- `todos`: The todo list, in file order.
- `notice`: The message `REPORT` displays.
