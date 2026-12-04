use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;

fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let stdin = io::stdin();

    loop {
        let mut message = String::new();

        println!("Enter a message (type 'exit' to quit):");
        stdin.lock().read_line(&mut message)?;

        if message.trim() == "exit" {
            break;
        }

        stream.write_all(message.as_bytes())?;

        let mut reply = String::new();
        reader.read_line(&mut reply)?;

        if reply.is_empty() {
            println!("Server disconnected.");
            break;
        }

        print!("Server: {reply}");
    }

    Ok(())
}