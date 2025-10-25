#[derive(Debug)]

pub struct Task{
        pub id: u32,
        pub description:String,
        pub status : Status //enum
}

#[derive(Debug)]

pub enum Status{
        Todo,
        Inprogress,
        Done
}

pub struct TaskManager{
        pub tasks : Vec<Task>,
}
impl TaskManager{
        pub fn new()->Self{ //Self is referencing to the type itself that means it returns TaskManager Struct
                TaskManager { tasks: Vec::new() }
        }
        pub fn add_task(&mut self,desc:String){
                let id = self.tasks.len() as u32 +1 ; // self.tasks.len() [method call auto borrowing]
                let task = Task{
                        id,
                        description:desc,
                        status : Status::Todo
                };
                self.tasks.push(task);
        }
        pub fn list_tasks(&self){
                for task in &self.tasks{ //borrowing
                        println!("{} : {} - {:?}", task.id,task.description, task.status)
                }
        }

        pub fn get_task(&self,id:u32)-> Option<&Task>{
                self.tasks.iter().find(|t: &&Task| t.id == id )
        }

}