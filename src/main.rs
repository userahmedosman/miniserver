use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    let mut buffer = [0u8; 512];
    let bytes_read = stream.read(&mut buffer)?;

    if bytes_read == 0 {
        return Ok(());
    }

    let received = String::from_utf8_lossy(&buffer[..bytes_read]);
    println!("Server received: {received}");

    if received.trim() == "Hello Server" {
        let reply = b"Hello Client";
        print!("Server sending: ");
        reply.iter().enumerate().for_each(|(_, x )| {
            print!("{}", *x as char);

        });
        std::io::stdout().flush()?;
        stream.write_all(reply)?;
        stream.flush()?;
    } else {
        stream.write_all(&buffer[..bytes_read])?;
        stream.flush()?;
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878")?;
    println!("Server listening on 127.0.0.1:7878");

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                if let Err(err) = handle_client(stream) {
                    eprintln!("Client error: {err}");
                }
            }
            Err(err) => {
                eprintln!("Connection failed: {err}");
            }
        }
    }

    Ok(())
}