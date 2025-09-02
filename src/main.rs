use std::io::{self, Write};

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
            _ => println!("Unknown command: {}", cmd),
        }
    }
}
