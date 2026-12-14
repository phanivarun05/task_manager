use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Status {
    Todo,
    InProgress,
    Done,
}
#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
    status: Status,
}

struct TaskManager {
    tasks: BTreeMap<u32, Task>,
    next_id: u32,
}

impl Status {
    fn label(&self) -> &str {
        match self {
            Status::Todo => "todo",
            Status::InProgress => "in progress",
            Status::Done => "done",
        }
    }

    fn is_finished(&self) -> bool {
        match self {
            Status::Done => true,
            Status::InProgress | Status::Todo => false,
        }
    }
}

impl TaskManager {
    fn new() -> TaskManager {
        TaskManager {
            tasks: BTreeMap::new(),
            next_id: 1,
        }
    }

    fn add(&mut self, title: &str) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let task = Task {
            id,
            title: title.to_string(),
            status: Status::Todo,
        };
        self.tasks.insert(task.id, task);
        id
    }

    fn set_status(&mut self, id: u32, status: Status) -> bool {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.status = status;
            true
        } else {
            false
        }
    }

    fn get(&self, id: u32) -> Option<&Task> {
        self.tasks.get(&id)
    }

    fn count_by_status(&self, status: Status) -> usize {
        let mut count_statuses = 0;
        for task in self.tasks.values() {
            if task.status == status {
                count_statuses += 1;
            }
        }
        count_statuses
    }

    fn print_all(&self) {
        println!("========= All Tasks ==========");
        for (id, task) in &self.tasks {
            println!("[{}] {} ({:?})", id, task.title, task.status.label());
        }
    }

    fn titles_containig(&self, word: &str) -> Vec<&Task> {
        let mut titles_word = Vec::new();
        for task in self.tasks.values() {
            if task.title.contains(word) {
                titles_word.push(task);
            }
        }
        titles_word
    }

    fn rename(&mut self, id: u32, new_title: &str) -> bool {
        if let Some(task) = self.tasks.get_mut(&id) {
            task.title = String::from(new_title);
            true
        } else {
            false
        }
    }

    fn first_unfinished(&self) -> Option<&Task> {
        for task in self.tasks.values() {
            if !task.status.is_finished() {
                return Some(task);
            }
        }
        None
    }
}

fn main() {
    let mut tm1 = TaskManager::new();
    let ts5 = 13;
    let _ts1 = tm1.add("Prepare for exam");
    let _ts2 = tm1.add("Complete notes");
    let ts3 = tm1.add("Print key summary maps");
    let ts4 = tm1.add("Revise notes and sleep");
    match tm1.set_status(ts3, Status::InProgress) {
        true => println!("Successfully Updated Status"),
        false => println!("Failed to Update Status"),
    }
    match tm1.set_status(ts4, Status::Done) {
        true => println!("Successfully Updated Status"),
        false => println!("Failed to Update Status"),
    }
    match tm1.set_status(ts5, Status::Done) {
        true => println!("Successfully Updated Status"),
        false => println!("Failed to Update Status"),
    }
    tm1.print_all();
    let statuses = [Status::Todo, Status::InProgress, Status::Done];
    for status in statuses {
        let count = tm1.count_by_status(status);
        println!("Number of tasks in '{}' are {}", status.label(), count);
    }

    if let Some(task3) = tm1.get(ts3) {
        println!("The Task 3 is: {:?}", task3);
        if task3.status.is_finished() {
            println!("The task {} is finished", task3.title);
        };
    };

    match tm1.get(ts5) {
        Some(task) => println!("The Task is {:?}", task),
        None => println!("No task found with given id."),
    }

    let notes_titles = tm1.titles_containig("notes");
    println!(
        "The tasks with title containig 'notes' word are {:?}",
        notes_titles
    );

    match tm1.rename(ts4, "Revise notes and list 1 marks") {
        true => match tm1.get(ts4) {
            Some(task) => println!("The task title is renamed {:?}", task),
            None => println!("No task found"),
        },
        false => println!("failed to rename title"),
    }

    match tm1.first_unfinished() {
        Some(task) => println!("The first unfinished task is {:?}", task),
        None => println!("can't find unfinished task"),
    }
}
