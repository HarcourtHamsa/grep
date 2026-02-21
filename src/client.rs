use std::{
    io::{BufRead, Read, Write, stdin},
    net::TcpStream,
    thread,
};

use crate::util::parse_command;

pub fn init_tcp_client(server_addr: String) {
    let t1 = thread::spawn(move || {
        let mut stream =
            TcpStream::connect(&server_addr).expect("Should connect to server address");

        println!("Client Info:\nAddr: {}\n", server_addr);
        let mut message = b"Client connected!";
        stream.write(message);

        let mut buffer = [0u8; 512];

        loop {
            match stream.read(&mut buffer) {
                Ok(num_bytes) => {
                    if num_bytes == 0 {
                        println!("Connection closed");
                        break;
                    }
                }
                Err(e) => {
                    println!("Error: {}", e);
                    break;
                }
            }
        }
    });

    let t2 = thread::spawn(move || {
        let stdin = stdin();

        for line in stdin.lock().lines() {
            match line {
                Ok(text) => {
                    parse_command(text);
                }
                Err(e) => {
                    println!("Stdin error: {}", e);
                }
            }
        }
    });

    t1.join().unwrap();
    t2.join().unwrap();
}
