use std::io::{Write};
use std::io::{BufRead, BufReader};
use std::net::TcpStream;


fn main() -> std::io::Result<()> {
    let stream = TcpStream::connect("127.0.0.1:7878")?;

    let mut writer = stream.try_clone()?;
    let mut reader = BufReader::new(stream);

    let stdin = std::io::stdin();


    loop {
        let mut message = String::new();
        print!("Message: ");
        std::io::stdout().flush()?;
        stdin.read_line(&mut message)?;

        if message.trim() == "exit" {
            println!("Exiting");
            std::process::exit(0);
        }
        writer.write_all(message.as_bytes())?;
        writer.flush()?;

        let mut response = String::new();

        let bytes_read = reader.read_line(&mut response)?;
        if bytes_read == 0 {
            println!("\nNo replay from server, very sad !!!");
            return Ok(());
        } else {
            println!("\nClient received: {response}");
        }
    }

    Ok(())
} 