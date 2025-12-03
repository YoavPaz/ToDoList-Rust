use std::{io::{self, Write, stdin}, ptr::null};

use eframe::egui::{self, RichText};

struct ToDoList {
    list: Vec<(String, bool)>,
}

impl ToDoList {
    fn add_task(&mut self, task: String) {
        self.list.push((task, false));
    }

    fn remove_task(&mut self, index: usize) {
        self.list.remove(index);
    }

    fn check_task(&mut self, index: usize) {
        if let Some(task) = self.list.get_mut(index) {
            task.1 = !task.1;
        }
    }

    fn new() -> Self {
        Self { list: vec![] }
    }
}

fn add_task_dialog(list: &mut ToDoList) {
    print!("Task name: ");
    io::stdout().flush();

    let mut input: String = String::new();

    stdin().read_line(&mut input).expect("Fuck u.");

    list.add_task(input.trim().to_string());
}

fn remove_task_dialog(list: &mut ToDoList) {
    print!("Task index to remove: ");

    let mut input: String = String::new();

    stdin().read_line(&mut input).expect("Fuck u.");

    list.remove_task(input.trim().parse().unwrap());
}

fn check_task_dialog(list: &mut ToDoList) {
    print!("Task index to check (completed or not): ");
    io::stdout().flush();

    let mut input: String = String::new();

    stdin().read_line(&mut input).expect("Fuck u.");

    list.check_task(input.trim().parse().unwrap());
}

fn print_tasks(list: &ToDoList){
    for (i, (name, check)) in list.list.iter().enumerate(){
        println!("{}. {}: {}", i, name, check);
    }
}

fn run_gui(mut list: ToDoList) -> Result<(), eframe::Error>{
    let mut options = eframe::NativeOptions::default();
    options.centered = true;

    let mut text_box_input = String::new();

    eframe::run_simple_native("To Do List", options,  move |ctx, _frame| {
        egui::CentralPanel::default().show(ctx,  |ui| {
            ui.heading("To Do List");
            ui.vertical(|ui| { // add the thingies...
                let mut index_to_remove = None;
                for (i, (name, check)) in list.list.iter_mut().enumerate(){
                    ui.horizontal(|ui|{
                        if *check {
                            ui.label(RichText::new(format!("{}. {}: {}    ", i, name, check)).strikethrough());
                        }else{
                            ui.label(format!("{}. {}: {}    ", i, name, check));
                        }

                        ui.checkbox(check, ());
                        
                        if ui.button("❌").clicked(){
                            index_to_remove = Some(i);
                        }
                    });
                }

                if let Some(i) = index_to_remove{
                    list.remove_task(i);
                }
            });

            ui.horizontal(|ui|{
                let name_label = ui.label("Your Task To Add: ");
                ui.text_edit_singleline(&mut text_box_input)
                    .labelled_by(name_label.id);

                if ui.button("Add Task").clicked(){
                    list.add_task(text_box_input.clone());
                    text_box_input.clear();
                }
            });

            //ui.horizontal(|ui| {
            //    let name_label = ui.label("Your name: ");
            //    ui.text_edit_singleline(&mut name)
            //        .labelled_by(name_label.id);
            //});
            //ui.add(egui::Slider::new(&mut age, 0..=120).text("age"));
            //if ui.button("Increment").clicked() {
            //    age += 1;
            //}
            //ui.label(format!("Hello '{name}', age {age}"));
        });
    })
}

fn main() {


    let mut list = ToDoList::new();
    run_gui(list);
    // loop {
    //     println!("Choose what to do (1-3):");
    //     println!("1. Add Task");
    //     println!("2. Remove Task");
    //     println!("3. Check Task");
    //     println!("4. Print Tasks List");
    //     let mut input: String = String::new();

    //     stdin().read_line(&mut input).expect("Fuck u.");

    //     match input.trim() {
    //         "1" => {
    //             add_task_dialog(&mut list);
    //         }
    //         "2" => {
    //             remove_task_dialog(&mut list);
    //         }
    //         "3" => {
    //             check_task_dialog(&mut list);
    //         }
    //         "4" => {
    //             print_tasks(&list);
    //         }
    //         _ => {
    //             println!("Fuck you again.")
    //         }
    //     }
    // }
}
