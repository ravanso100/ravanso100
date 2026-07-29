use csv::{Reader,Writer};
use serde::{Serialize,Deserialize};
use std::fs::File;
use std::io::{self, Read};
use std::str::Bytes;
#[derive(Serialize,Deserialize,Debug)]
pub struct Task{
    pub task_name:String,
    pub task_description:String,
    pub task_complete:String
}
pub fn load_tasks()->Vec<Task>{
    let mut tasks:Vec<Task>=vec![];
    let mut file: File=File::open("task.csv").unwrap_or_else(|_| File::create("task.csv").unwrap());
    let mut contents: String=String::new();
    match file.read_to_string(& mut contents){
        Ok(_)=>{
            let mut reader=Reader::from_reader(contents.as_bytes());
            for result in reader.deserialize(){
                let task:Task=result.unwrap();
                tasks.push(task);
            }
        },
        Err(_)=>{},
    }
    tasks
}
pub fn save_tasks(tasks:&Vec<Task>){
    let file: File=File::create("task.csv").unwrap();
    let mut writer: Writer<File>=Writer::from_writer(file);
    for task in tasks{
        writer.serialize(task).unwrap();
    }
}