use std::io::{Read, Write};
use std::net::TcpStream;

fn main() -> std::io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;

    let message = b"Hello Server";
    print!("Client sending: ");
    message.iter().enumerate().for_each(|(_, x )| { print!("{}", *x as char); });
    stream.write_all(message)?;
    stream.flush()?;

    let mut buffer = [0u8; 512];
    let bytes_read = stream.read(&mut buffer)?;
    let response = String::from_utf8_lossy(&buffer[..bytes_read]);

    println!("\nClient received: {response}");
    Ok(())
}