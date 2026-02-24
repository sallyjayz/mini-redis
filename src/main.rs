use mini_redis::infrastructure::tcp::server::run_server;

#[tokio::main]
async fn main(){

    //Connect to a Redis server and establish a client connection
    let _r = match redis::Client::open("redis://127.0.0.1:6379") {
        Ok(client) => match client.get_multiplexed_async_connection().await {
            Ok(conn) => {
                println!("connected");
                conn
            }
            Err(e) => {
                println!("Failed to connect to Redis: {e}");
                return;
            }
        },
        Err(e) => {
            println!("Failed to create Redis client: {e}");
            return;
        }
    };

    // 2) Start your TCP proxy server (still uses URL internally per client)
    let listen_addr = "127.0.0.1:7000";
    let redis_url = "redis://127.0.0.1:6379";

    if let Err(e) = run_server(listen_addr, redis_url).await {
        eprintln!("server error: {e}");
    }
    

}
