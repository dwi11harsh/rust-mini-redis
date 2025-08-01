use tokio::task;

#[tokio::main]
async fn main() {
    let v = vec![1, 2, 3, 4, 5];

    task::spawn(async move {
        println!("vector: {:?}", v);
    })
    .await
    .unwrap();
}
