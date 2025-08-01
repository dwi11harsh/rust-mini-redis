#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        // do some shit...
        "return val"
    });

    // some more shit
    let out = handle.await.unwrap();
    println!("GOT: {out}");
}
