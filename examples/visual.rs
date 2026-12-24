//! A small web page powered by the real program.
//!
//! Run `cargo run --example visual`, then open http://localhost:8080
//!
//! This is a local simulation: the page's buttons call the same
//! `process_instruction` function Solana would call, on accounts kept in memory.

use solana_counter::{process_instruction, state::Counter};
use solana_program::{account_info::AccountInfo, pubkey::Pubkey};
use std::{
    io::{BufRead, BufReader, Result, Write},
    net::{TcpListener, TcpStream},
    time::Duration,
};

struct Demo {
    program_id: Pubkey,
    counter: Pubkey,
    alice: Pubkey,
    bob: Pubkey,
    data: Vec<u8>,
}

impl Demo {
    fn new() -> Self {
        Self {
            program_id: Pubkey::new_unique(),
            counter: Pubkey::new_unique(),
            alice: Pubkey::new_unique(),
            bob: Pubkey::new_unique(),
            data: vec![0; Counter::SIZE],
        }
    }

    /// Run one instruction and describe what happened.
    fn send(&mut self, user: Pubkey, instruction: u8) -> String {
        let system = Pubkey::default();
        let (mut lamports_a, mut lamports_b) = (1, 1);
        let accounts = [
            AccountInfo::new(
                &self.counter,
                true,
                true,
                &mut lamports_a,
                &mut self.data,
                &self.program_id,
                false,
            ),
            AccountInfo::new(&user, true, false, &mut lamports_b, &mut [], &system, false),
        ];
        match process_instruction(&self.program_id, &accounts, &[instruction]) {
            Ok(()) => "ok".to_string(),
            Err(error) => format!("{error:?}"),
        }
    }

    fn json(&self, result: &str) -> String {
        let count = match Counter::load(&self.data) {
            Ok(counter) => format!("\"{}\"", counter.count),
            Err(_) => "null".to_string(),
        };
        let bytes = &self.data;
        format!(r#"{{"result":"{result}","count":{count},"bytes":{bytes:?}}}"#)
    }
}

fn main() -> Result<()> {
    // 127.0.0.1 means only this computer can open the page.
    let listener = TcpListener::bind("127.0.0.1:8080")?;
    println!("Open http://localhost:8080 (press Ctrl+C to stop)");

    let mut demo = Demo::new();
    for stream in listener.incoming() {
        // One broken connection should not stop the demo.
        if let Err(error) = stream.and_then(|stream| answer(stream, &mut demo)) {
            eprintln!("Connection problem: {error}");
        }
    }
    Ok(())
}

fn answer(mut stream: TcpStream, demo: &mut Demo) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut lines = BufReader::new(&stream).lines();
    let request = lines.next().transpose()?.unwrap_or_default();
    // Read the remaining headers, up to the blank line that ends them.
    for line in lines {
        if line?.is_empty() {
            break;
        }
    }

    let path = request.rsplit_once(' ').map_or("", |(start, _)| start);
    let (kind, body) = match path {
        "GET /" => ("text/html", include_str!("visual.html").to_string()),
        "GET /state" => ("application/json", demo.json("ready")),
        "POST /reset" => {
            *demo = Demo::new();
            ("application/json", demo.json("ready"))
        }
        _ => {
            let (user, instruction) = match path {
                "POST /alice/0" => (demo.alice, 0),
                "POST /alice/1" => (demo.alice, 1),
                "POST /alice/2" => (demo.alice, 2),
                "POST /bob/0" => (demo.bob, 0),
                "POST /bob/1" => (demo.bob, 1),
                "POST /bob/2" => (demo.bob, 2),
                _ => {
                    return stream.write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    );
                }
            };
            let result = demo.send(user, instruction);
            ("application/json", demo.json(&result))
        }
    };
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {kind}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}
