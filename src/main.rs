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
    #[allow(dead_code)]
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
            println!("[{}] {} ({:?})", id, task.title, task.status);
        }
    }
}

fn main() {
    let mut tm1 = TaskManager::new();
    let ts5 = 13;
    let _ts1 = tm1.add("Prepare for exam");
    let _ts2 = tm1.add("Complete notes");
    let ts3 = tm1.add("Print key summary maps");
    let ts4 = tm1.add("Revise and sleep");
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
    let no_of_statuses = tm1.count_by_status(Status::Todo);
    println!("Number of statuses in Todo are {no_of_statuses}");
}
