use std::io::{self, Write, stdin, stdout};

struct Task {
    description: String,
    completed: bool,
}

fn clear_screen() {
    println!("\x1B[2J\x1B[1;1H");
}

fn main() {
    let mut tasks: Vec<Task> = Vec::new();
    let mut user_input = String::new();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        // Getting the user input
        io::stdin()
            .read_line(&mut user_input)
            .expect("cant read the line");

        //Creating a command and args
        let command = user_input.trim().to_string(); // create owned String
        user_input.clear(); // safe now
        let mut parts = command.splitn(2, ' '); // split into at most 2 parts
        let cmd = parts.next().unwrap(); // safe unwrap
        let args = parts.next(); // optional args

        // Match the command
        match cmd {
            "exit" => {
                println!("Exiting ...");
                break;
            }
            "clear" => clear_screen(),
            "help" => println!("Commands: add <task>, clear, exit, toggle <task index>"),
            "add" => {
                if let Some(task_desc) = args {
                    tasks.push(Task {
                        description: task_desc.to_string(),
                        completed: false,
                    });
                } else {
                    println!("Usage: add <task>");
                }
            }
            "toggle" => {
                let Some(index_str) = args else {
                    println!("Usage: toggle <index>");
                    continue;
                };
                let Ok(index) = index_str.parse::<usize>() else {
                    println!("Invalid Index");
                    continue;
                };

                let idx = index.saturating_sub(1);
                match tasks.get_mut(idx) {
                    Some(task) => {
                        task.completed = !task.completed;
                        let status = if task.completed { "done" } else { "not done" };
                        println!("Task {} is now {}", index, status);
                    }
                    None => println!("No task at index {}", index),
                }
            }
            "ls" | "list" => {
                if tasks.is_empty() {
                    println!("No tasks yet.");
                }
                for (i, task) in tasks.iter().enumerate() {
                    let statuts = if task.completed { "[x]" } else { "[ ]" };
                    println!("  {}. {} {}", i + 1, task.description, statuts);
                }
            }
            "remove" | "rm" => {
                let Some(index_str) = args else {
                    println!("Usage: remove <index>");
                    continue;
                };
                let Ok(index) = index_str.parse::<usize>() else {
                    println!("Invalid Index");
                    continue;
                };

                let idx = index.saturating_sub(1);
                if idx < tasks.len() {
                    let removed = tasks.remove(idx);
                    println!("Removed Task: {}: {}", index, removed.description);
                } else {
                    println!("No tasks at index {}", idx);
                }
            }
            "edit" => {
                let Some(index_str) = args else {
                    println!("Usage: edit <index> ");
                    continue;
                };

                let Ok(index) = index_str.parse::<usize>() else {
                    println!("Invalid indedx");
                    continue;
                };
                let idx = index.saturating_sub(1);
                let mut new_task = String::new();
                println!("Enter the new Task");
                print!("> ");
                stdout().flush().unwrap();
                stdin().read_line(&mut new_task).unwrap();
                let new_task_trim = new_task.trim();

                if let Some(task) = tasks.get_mut(idx) {
                    task.description = new_task_trim.to_string();
                    println!("Task {} updated", index);
                } else {
                    println!("No tasks at indedx {}", index);
                }
            }
            _ => println!("Unknown command: {} Use help", cmd),
        }
    }
}
