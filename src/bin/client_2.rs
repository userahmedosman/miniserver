use std::io::{Write};
use std::io::{BufRead, BufReader};
use std::net::TcpStream;


fn main() -> std::io::Result<()> {
    let stream = TcpStream::connect("127.0.0.1:7878")?;

    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    let message = b"Hi server please replay!\n";
    print!("Client_2 sending: ");
    
    let data = String::from_utf8_lossy(&message[..message.len()]);
    print!("{data}");
    writer.write_all(message)?;
    writer.flush()?;

    let mut response = String::new();

    let bytes_read = reader.read_line(&mut response)?;
    if bytes_read == 0{
        println!("\nNo replay from server, very sad !!!");
        return Ok(());
    }else{

        println!("\nClient received: {response}");
    }


    Ok(())
} 