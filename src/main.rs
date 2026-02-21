use std::env::args;

use crate::{client::init_tcp_client, database::Database, server::init_tcp_server};

mod client;
mod database;
mod server;
mod util;

fn main() {
    let addr = "127.0.0.1:8080";
    let args: Vec<String> = args().collect();

    Database::init(); // load database

    match args.get(1) {
        Some(command) => match command.as_str() {
            "server" => {
                init_tcp_server(addr.to_string());
            }
            "client" => {
                init_tcp_client(addr.to_string());
            }
            _ => panic!("Invalid command"),
        },
        None => panic!("Command not found"),
    }
}
