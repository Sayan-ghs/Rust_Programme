mod task;
use task::{Task,Status};
use std::env;

use crate::task::TaskManager;

fn main(){
    // let t1 = Task{
    //     id:1,
    //     description:String :: from("Learn Rust"),
    //     status:Status::Todo
    // };
    // println!("{:?}",t1); // create and print task
    let arg:Vec<String> = env::args().collect();
    if arg.len()<2{
        println!("Usage: add <task> | list");
        return
    }
    let mut manager = TaskManager::new();
    match arg[1].as_str(){
        "add" => manager.add_task(arg[2].clone()),
        "list" => manager.list_tasks(),
        _ => println!("unknown command"),
    }
}

