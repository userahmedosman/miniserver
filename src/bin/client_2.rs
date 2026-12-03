use std::io::{Read, Write};
use std::net::TcpStream;


fn main() -> std::io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;

    let message = b"Hi server please replay!\n";
    print!("Client_2 sending: ");
    
    let data = String::from_utf8_lossy(&message[..message.len()]);
    print!("{data}");
    stream.write_all(message)?;
    stream.flush()?;
    let mut buffer = [0u8; 512];
    let bytes_read = stream.read(&mut buffer)?;
    if bytes_read == 0{
        println!("\nNo replay from server, very sad !!!");
        return Ok(());
    }else{
        let response = String::from_utf8_lossy(&buffer[..bytes_read]);

        println!("\nClient received: {response}");
    }


    Ok(())
} 