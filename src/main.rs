use mini_redis::{Connection, Frame};
use tokio::net::{TcpListener, TcpStream};

#[tokio::main]
async fn main() {
    // Bind the listener to address
    let listener = TcpListener::bind("127.0.0.1:6379").await.unwrap();

    loop {
        // The second item contains the IP and port of new connection
        let (socket, _) = listener.accept().await.unwrap();

        // Spawn a new task and move the socket into it
        // coz without this the thread will block to a single inbound connection
        // and process one connection at a time
        tokio::spawn(async move {
            process(socket).await;
        });
    }
}

async fn process(socket: TcpStream) {
    use mini_redis::Command::{self, Get, Set};
    use std::collections::HashMap;

    // A hashmap is used to store the data
    let mut db = HashMap::new();

    // The `Connection` lets us read/write redis **frames** instead of byte streams
    // The `Connection` type is defined in mini-redis
    // Connection provided my mini_redis handles parsing frames from the socket
    let mut connection = Connection::new(socket);

    // Process multiple frames in a loop
    while let Some(frame) = connection.read_frame().await.unwrap() {
        let response = match Command::from_frame(frame).unwrap() {
            Set(cmd) => {
                // The value is stored as `Vec<u8>`
                db.insert(cmd.key().to_string(), cmd.value().to_vec());
                Frame::Simple("OK".to_string())
            }
            Get(cmd) => {
                if let Some(value) = db.get(cmd.key()) {
                    // `Frame::Bulk` expects data to be of type `Bytes`
                    Frame::Bulk(value.clone().into())
                } else {
                    Frame::Null
                }
            }
            cmd => panic!("Unimplemented: {cmd:?}"),
        };

        if let Err(_) = connection.write_frame(&response).await {
            break;
        }
    }
}
