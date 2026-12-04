use std::collections::HashMap;
use std::io::{Write};
use std::io::{BufRead, BufReader};
use std::net::{TcpListener, TcpStream};
use miniserver::*;

fn handle_client(stream: TcpStream) -> std::io::Result<()> {
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    let mut message = String::new();

    loop {
        message.clear();

        let bytes_read = reader.read_line(&mut message)?;

        if bytes_read == 0 {
            println!("Client disconnected");
            break;
        }

        match message.trim() {
            "Hello Server" => {
                println!("[TC] Server received: {message}");
                writer.write_all(b"Hello Client\n")?;
                writer.flush()?;
            }
            "How are you" => {
                println!("[TC] Server received: {message}");
                writer.write_all(b"I'm fine, how about you\n")?;
                writer.flush()?;
            }
            _ => {
                println!("[UC] Server received: {message}");
                let reply = "Thanks for your messaging\n";
                println!("Server reply: {reply}");
                writer.write_all(reply.as_bytes())?;
                writer.flush()?;
            }
        }
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("Server listening on 127.0.0.1:7878");
    let pool = ThreadPool::new(4); // fixed thread pool

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {

                pool.execute(move || {
                    if let Err(err) = handle_client(stream) {
                    eprintln!("Client error: {err}");
                    }
                });
                    
            }
            Err(err) => {
                eprintln!("Connection failed: {err}");
            }
        }
    }

    Ok(())
}