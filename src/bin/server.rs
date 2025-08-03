#![allow(dead_code)]

use mini_redis::{Connection, Frame};
use tokio::net::{TcpListener, TcpStream};
use std::collections::HashMap;
use bytes::Bytes;
use std::sync::{Arc, Mutex};

type Db = Arc<Mutex<HashMap<String, Bytes>>>;

#[tokio::main]
async fn main() {
    let port = 6379;
    // Bind the listener to address
    let listener = TcpListener::bind("127.0.0.1:{port}").await.unwrap();

    println!("listening on port: {port}");

    let db:Db = Arc::new(Mutex::new(HashMap::new()));

    loop {
        // The second item contains the IP and port of new connection
        let (socket, connection) = listener.accept().await.unwrap();

        let db = db.clone();

        // Spawn a new task and move the socket into it
        // coz without this the thread will block to a single inbound connection
        // and process one connection at a time
        println!("new connection accepted: {connection}");
        tokio::spawn(async move {
            process(socket, db).await;
        });
    }
}

async fn process(socket: TcpStream, db: Db) {
    use mini_redis::Command::{self, Get, Set};

    // The `Connection` lets us read/write redis **frames** instead of byte streams
    // The `Connection` type is defined in mini-redis
    // Connection provided my mini_redis handles parsing frames from the socket
    let mut connection = Connection::new(socket);

    // Process multiple frames in a loop
    while let Some(frame) = connection.read_frame().await.unwrap() {
        let response = match Command::from_frame(frame).unwrap() {
            Set(cmd) => {
                let mut db = db.lock().unwrap();
                db.insert(cmd.key().to_string(), cmd.value().clone());
                Frame::Simple("OK".to_string())
            }
            Get(cmd) => {
                let db = db.lock().unwrap();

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

