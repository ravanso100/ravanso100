use rocket::{http::Status, serde::json::Json, *};
mod task;
use task::*;
#[get("/tasks")]
fn fetch_tasks()->Json<Vec<Task>>{
    let tasks:Vec<Task>=load_tasks();
    Json(tasks)
}
#[get("/tasks/sourabh")]
fn things()->Json<Vec<u8>>{
    let things:Vec<u8>=vec![1,2,3,4];
    Json(things)
}
#[post("/create",format="json",data="<task>")]
fn create_task(task:Json<Task>)->Status{
     let mut tasks: Vec<Task>=load_tasks();
     if let Some(_index)=tasks.iter().position(|x: &Task| x.task_name==task.0.task_name){
        return Status::Conflict;
     }
     tasks.push(task.0);
     save_tasks(&tasks);
     Status::Created
}
#[put("/update",format="json",data="<task>")]
fn update_task(task:Json<Task>)->Status{
     let mut tasks: Vec<Task>=load_tasks();
     if let Some(index)=tasks.iter().position(|x: &Task| x.task_name==task.0.task_name){
        tasks.remove(index);
        tasks.insert(index, task.0);
        save_tasks(&tasks);
        return Status::NoContent;
     }else{
        return Status::NotFound;
     }
    
}

#[delete("/update",format="json",data="<task>")]
fn delete_task(task:Json<Task>)->Status{
     let mut tasks: Vec<Task>=load_tasks();
     if let Some(index)=tasks.iter().position(|x: &Task| x.task_name==task.0.task_name){
        tasks.remove(index);
        save_tasks(&tasks);
        return Status::NoContent;
     }else{
        return Status::NotFound;
     }
    
}

#[launch]
fn rocket()->_{
    rocket::build().mount("/", routes!(fetch_tasks,things,create_task,update_task,delete_task))
}
