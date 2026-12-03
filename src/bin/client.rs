use std::io::{Read, Write};
use std::net::TcpStream;


fn main() -> std::io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;

    let message = b"Hello Server";
    print!("Client sending: ");
    
    let data = String::from_utf8_lossy(&message[..message.len()]);
    print!("{data}");
    stream.write_all(message)?;

    // second stream message
    let message = b"How are you";
    print!("\nClient sending: ");
    stream.write_all(message)?;
    let data = String::from_utf8_lossy(&message[..message.len()]);
    print!("{data}");
    stream.flush()?;

    let mut buffer = [0u8; 512];
    let bytes_read = stream.read(&mut buffer)?;
    let response = String::from_utf8_lossy(&buffer[..bytes_read]);
    if response.trim() == "Hello Client"{
        println!("\nClient received: {response}");
    }

    let mut buffer = [0u8; 512];
    let bytes_read = stream.read(&mut buffer)?;
    let response = String::from_utf8_lossy(&buffer[..bytes_read]);

    if response.trim() == "I'm fine, how about you"{
        println!("Client received: {response}");
    }

    Ok(())
}