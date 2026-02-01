use std::io;

fn main() {
    #[derive(Debug)]
    struct ToDoItem {
        id: usize,
        description: String,
        completed: bool,
    }

    let mut todo_list: Vec<ToDoItem> = vec![];
    let mut id_counter: usize = 0;

    // impl ToDoItem {
    //     fn add_new(description: String) -> ToDoItem {
    //         ToDoItem {
    //             description,
    //             completed: false,
    //         }
    //     }
    //     //TODO Update the return type
    //     // fn mark_complete(index: u32){

    //     // }
    // }

    println!("\nHello Welcome, What do you want to do today?\n");

    loop {
        println!(
            "Enter one of the following menu option\n\n 1: New Todo\n 2: View Todo\n 3: Update Todo\n"
        );
        let mut menu_select = String::new();
        let mut description_input = String::new();

        io::stdin()
            .read_line(&mut menu_select)
            .expect("Failed to read line");

        let menu_select: u32 = match menu_select.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match menu_select {
            1 => {
                println!("-------------------------------------");
                println!("\n Menu -> NewTodo\n");

                println!("Enter your todo description\n");

                io::stdin()
                    .read_line(&mut description_input)
                    .expect("Failed to read line");

                // println!("To do Data {}", description_input);

                let new_todo_item = ToDoItem {
                    id: id_counter,
                    description: description_input,
                    completed: false,
                };

                todo_list.push(new_todo_item);

                // println!("{:?}", todo_list);
                println!("{:?}", todo_list.get(1));

                id_counter += 1;
                // println!("New counter number {}", id_counter);
                println!("\n-------------------------------------\n");
            }
            2 => {
                println!("-------------------------------------");
                println!("\n Menu -> View Todo\n");
                println!("{:?}", todo_list);
                println!("\n-------------------------------------\n");
            }
            3 => {
                println!("-------------------------------------");
                println!("\n Menu -> Update Todo\n");
                println!("\n-------------------------------------\n");
            }
            _ => {
                println!("-------------------------------------");
                println!("\n Invalid menu option {menu_select}\n");
                println!("\n-------------------------------------\n");
            }
        }
    }
}
