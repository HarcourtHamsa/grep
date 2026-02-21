use std::{
    io::Read,
    net::{TcpListener, TcpStream},
};

pub fn init_tcp_server(addr: String) {
    let listener_result = TcpListener::bind(&addr);

    match listener_result {
        Ok(listener) => {
            println!("Server Info: \nPort: {}", addr);

            for stream in listener.incoming() {
                match stream {
                    Ok(mut s) => process_stream(&mut s),
                    Err(e) => panic!("TCP Stream error: {}", e),
                }
            }
        }
        Err(e) => panic!("Error binding listener: {}", e),
    }
}

fn process_stream(stream: &mut TcpStream) {
    println!("New connection: {:#?}", stream.peer_addr().unwrap());
    let mut buffer = [0u8; 512];

    loop {
        match stream.read(&mut buffer) {
            Ok(num_bytes) => {
                if num_bytes == 0 {
                    break;
                }

                println!(
                    "Message (Received): {}",
                    String::from_utf8_lossy(&buffer[..num_bytes])
                );
            }
            Err(e) => {
                panic!("Error reading bytes: {}", e);
            }
        }
    }
}
