use std::io::{Write};
use std::io::{BufRead, BufReader};
use std::net::TcpStream;

fn main() -> std::io::Result<()> {
    let stream = TcpStream::connect("127.0.0.1:7878")?;
    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    let message = b"Hello Server\n";
    print!("Client sending: ");
    
    let data = String::from_utf8_lossy(&message[..message.len()]);
    print!("{data}");
    writer.write_all(message)?;

    // second stream message
    let message = b"How are you\n";
    print!("\nClient sending: ");
    writer.write_all(message)?;
    let data = String::from_utf8_lossy(&message[..message.len()]);
    print!("{data}");
    writer.flush()?;

    let mut response = String::new();
    let _ = reader.read_line(&mut response)?;

    if response.trim() == "Hello Client"{
        println!("\nClient received: {response}");
    }

    let mut response = String::new();
    let _ = reader.read_line(&mut response)?;

    if response.trim() == "I'm fine, how about you"{
        println!("Client received: {response}");
    }

    Ok(())
}