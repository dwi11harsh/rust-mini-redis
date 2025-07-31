#[tokio::main]
async fn main() {
    let handle = greet();

    println!(
        "handle before await: {}",
        std::any::type_name_of_val(&handle)
    );

    let spawn_handle = tokio::spawn(handle);
    println!(
        "spawn_handle from main: {}",
        std::any::type_name_of_val(&spawn_handle)
    );
}

async fn greet() {
    // some async stuff
    println!("at async greet");
}
