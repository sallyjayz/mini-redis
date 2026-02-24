use crate::application::redis_service::RedisService;
use crate::infrastructure::tcp::protocol::{parse_command, Command};
use redis::RedisResult;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
};

pub async fn run_server(listen_addr: &str, redis_url: &str) -> RedisResult<()> {
    let listener = TcpListener::bind(listen_addr).await?;
    println!("mini-redis-proxy listening on {listen_addr}");

    loop {
        let (socket, _) = listener.accept().await?;
        let redis_url = redis_url.to_string();

        tokio::spawn(async move {
            if let Err(e) = handle_client(socket, &redis_url).await {
                eprintln!("client error: {e}");
            }
        });
    }
}

async fn handle_client(socket: TcpStream, redis_url: &str) -> RedisResult<()> {
    // connect to real redis for this client
    let client = redis::Client::open(redis_url)?;
    let conn = client.get_multiplexed_async_connection().await?;
    let mut svc = RedisService::new(conn);

    let (read_half, mut write_half) = socket.into_split();
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();

    write_half.write_all(b"mini-redis-proxy ready\n").await?;

    loop {
        line.clear();
        let n = reader.read_line(&mut line).await?;
        if n == 0 {
            break;
        }

        match parse_command(&line) {
            Ok(Command::Set { key, value, ttl_secs }) => {
                let result = match ttl_secs {
                    Some(ttl) => svc.set_key_with_ttl(&key, &value, ttl).await,
                    None => svc.set_key(&key, &value).await,
                };

                match result {
                    Ok(_) => write_half.write_all(b"OK\n").await?,
                    Err(_) => write_half.write_all(b"ERR redis error\n").await?,
                }
            }

            Ok(Command::Get { key }) => match svc.get_key(&key).await {
                Ok(Some(v)) => write_half.write_all(format!("{v}\n").as_bytes()).await?,
                Ok(None) => write_half.write_all(b"(nil)\n").await?,
                Err(_) => write_half.write_all(b"ERR redis error\n").await?,
            },

            Ok(Command::Del { key }) => match svc.del_key(&key).await {
                Ok(n) => write_half.write_all(format!("{n}\n").as_bytes()).await?,
                Err(_) => write_half.write_all(b"ERR redis error\n").await?,
            },

            Err(_) => {
                write_half.write_all(b"ERR syntax error\n").await?;
            }
        }
    }

    Ok(())
}