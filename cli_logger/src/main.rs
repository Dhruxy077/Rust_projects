#[warn(unused_imports)]
use core::result::Result;
use log::{error, info, warn};
#[allow(dead_code)]
#[derive(Debug)]
enum ProcessStatus {
    Pending,
    Running,
    Failed(String),
    Completed,
}
#[allow(dead_code)]
#[derive(Debug)]
struct Process {
    id: u32,
    name: String,
    status: ProcessStatus,
}

#[warn(unused_imports)]
impl Process {
    fn new(id: u32, name: String, status: ProcessStatus) -> Process {
        info!("Creating new process: {} (ID: {})", name, id);
        Process { id, name, status }
    }

    fn get_process(tasks: &Vec<Process>, id: u32) -> Result<&Process, String> {
        if tasks.is_empty() {
            warn!("Attempted to search an empty task list.");
            return Err(String::from("No Processes are running currently"));
        }

        for task in tasks {
            if task.id == id {
                info!("Successfully fetched process ID: {}", id);
                return Ok(task);
            }
        }
        warn!("Process ID {} not found in the task list", id);
        Err(format!("No process found with the id: {}", id))
    }

    fn fail_process(&mut self, reason: &str) {
        self.status = ProcessStatus::Failed(String::from(reason));
        error!("Process {} FAILED! Reason: {}", self.name, reason);
    }
}

fn main() {
    env_logger::init();
    info!("Starting CLI Task Logger...");

    let mut tasks: Vec<Process> = Vec::new();

    let task1 = Process::new(1, String::from("DB_Migration"), ProcessStatus::Running);
    let task2 = Process::new(2, String::from("Cache_clear"), ProcessStatus::Running);
    let task3 = Process::new(3, String::from("Loading hyprland"), ProcessStatus::Pending);
    let task4 = Process::new(4, String::from("starting kernel"), ProcessStatus::Completed);
    let task5 = Process::new(
        5,
        String::from("loading bluetooth"),
        ProcessStatus::Failed(String::from("failed")),
    );
    tasks.push(task1);
    tasks.push(task2);
    tasks.push(task3);
    tasks.push(task4);
    tasks.push(task5);

    // println!("{:#?}", tasks);
    let _ = Process::get_process(&tasks, 1);

    // Test a failed fetch to trigger the warning
    let _ = Process::get_process(&tasks, 99);
}
