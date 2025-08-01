#![allow(unused_must_use)]

use std::io;
use tokio::task;
use tokio::time;
use tokio::time::Duration;

#[tokio::main]
async fn main() -> io::Result<()> {
    let original_task = task::spawn(async {
        let _detached_task = task::spawn(async {
            time::sleep(Duration::from_millis(10));

            println!("♫ still alive and kickin ♫");
        });
    });

    original_task
        .await
        .expect("The task being joined has panicketd");
    println!("The original task has joined");

    // making sure that new task has enough time to run
    time::sleep(Duration::from_millis(10000));

    Ok(())
}
