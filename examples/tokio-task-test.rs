#[tokio::main]
async fn main() {
    let handle = tokio::spawn(greet(String::from("from main")));
    call_greet().await;
    println!("at main before await");
    // more work
    handle.await.unwrap();
    println!("at main after await");
}

async fn greet(str: String) {
    // some async stuff
    println!("called greet from :{str}");
}

async fn call_greet() {
    println!("at call_greet");
    let task = tokio::spawn(greet(String::from("from call_greet")));

    // Yield to allow task to start
    tokio::task::yield_now().await;
    println!("at call_greet after yield");

    // Explicitly wait for completion
    task.await.expect("Task failed");
}
